// SPDX-License-Identifier: GPL-3.0-only
//! Async socket primitives for the RustV TLS client. rustls owns all
//! protocol state, peer authentication, keys, records and byte buffers.
use rustls::{pki_types::ServerName, ClientConfig, ClientConnection};
use std::{
    future::poll_fn,
    io::{self, IoSlice, Read, Write},
    pin::Pin,
    sync::Arc,
    task::{Context, Poll},
};
use tokio::io::{AsyncRead, AsyncWrite, ReadBuf};

#[allow(unused, nonstandard_style)]
#[forbid(unsafe_code)]
mod policy {
    include!(concat!(env!("RUSTV_CORE_DIR"), "/tls_io.rs"));
}

use policy::{rv__Event as Event, rv__Request as Request, rv__Step as Step};

// A Pending operation already registered its waker. Represent it as
// WouldBlock only for the duration of the synchronous rustls call.
struct Socket<'a, 'b, T>(&'a mut T, &'a mut Context<'b>);

fn nonblocking<T>(result: Poll<io::Result<T>>) -> io::Result<T> {
    match result {
        Poll::Ready(value) => value,
        Poll::Pending => Err(io::ErrorKind::WouldBlock.into()),
    }
}

impl<T: AsyncRead + Unpin> Read for Socket<'_, '_, T> {
    fn read(&mut self, bytes: &mut [u8]) -> io::Result<usize> {
        let mut target = ReadBuf::new(bytes);
        nonblocking(Pin::new(&mut *self.0).poll_read(self.1, &mut target))?;
        Ok(target.filled().len())
    }
}

impl<T: AsyncWrite + Unpin> Write for Socket<'_, '_, T> {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        nonblocking(Pin::new(&mut *self.0).poll_write(self.1, bytes))
    }

    fn write_vectored(&mut self, chunks: &[IoSlice<'_>]) -> io::Result<usize> {
        nonblocking(Pin::new(&mut *self.0).poll_write_vectored(self.1, chunks))
    }

    fn flush(&mut self) -> io::Result<()> {
        nonblocking(Pin::new(&mut *self.0).poll_flush(self.1))
    }
}

pub(crate) struct Stream<T> {
    transport: T,
    session: ClientConnection,
    closing: bool,
}

pub(crate) async fn connect<T: AsyncRead + AsyncWrite + Unpin>(
    config: Arc<ClientConfig>,
    name: ServerName<'static>,
    transport: T,
) -> io::Result<Stream<T>> {
    let session = ClientConnection::new(config, name)
        .map_err(|error| io::Error::new(io::ErrorKind::InvalidInput, error))?;
    let mut stream = Stream {
        transport,
        session,
        closing: false,
    };
    poll_fn(|cx| stream.drive(cx, Request::v_Connect, &[], None)).await?;
    Ok(stream)
}

impl<T: AsyncRead + AsyncWrite + Unpin> Stream<T> {
    fn drive(
        &mut self,
        cx: &mut Context<'_>,
        request: Request,
        input: &[u8],
        mut output: Option<&mut ReadBuf<'_>>,
    ) -> Poll<io::Result<usize>> {
        let mut socket = Socket(&mut self.transport, &mut *cx);
        let session = &mut self.session;
        let mut count = 0;
        let mut error = None;
        let mut rejection = None;
        let mut perform = |step| -> io::Result<Event> {
            match step {
                Step::v_Handshake => {
                    if session.is_handshaking() {
                        return Ok(Event::v_More);
                    }
                }
                Step::v_Emit => {
                    if session.wants_write() {
                        if session.write_tls(&mut socket)? == 0 {
                            return Err(io::ErrorKind::WriteZero.into());
                        }
                        if session.wants_write() {
                            return Ok(Event::v_More);
                        }
                    }
                }
                Step::v_Receive => {
                    if session.read_tls(&mut socket)? == 0 {
                        return Ok(Event::v_End);
                    }
                    if let Err(issue) = session.process_new_packets() {
                        rejection = Some(io::Error::new(io::ErrorKind::InvalidData, issue));
                        return Ok(Event::v_Rejected);
                    }
                }
                Step::v_Alert => {
                    if session.wants_write() {
                        let _ = session.write_tls(&mut socket);
                    }
                }
                Step::v_Take => {
                    let target = output.as_deref_mut().expect("read destination");
                    let size = target.remaining().min(16 * 1024);
                    match session.reader().read(target.initialize_unfilled_to(size)) {
                        Err(issue) if issue.kind() == io::ErrorKind::WouldBlock => {
                            return Ok(Event::v_More);
                        }
                        result => {
                            count = result?;
                            target.advance(count);
                        }
                    }
                }
                Step::v_Queue => {
                    count = session.writer().write(input)?;
                    if count == 0 {
                        return Err(io::ErrorKind::WriteZero.into());
                    }
                }
                Step::v_Notify => {
                    if !self.closing {
                        self.closing = true;
                        session.send_close_notify();
                    }
                }
                Step::v_Flush => socket.flush()?,
                Step::v_Shutdown => nonblocking(Pin::new(&mut *socket.0).poll_shutdown(socket.1))?,
            }
            Ok(Event::v_Done)
        };
        let result = policy::rv__poll_tls(request, |step| match perform(step) {
            Ok(event) => event,
            Err(issue) if issue.kind() == io::ErrorKind::WouldBlock => Event::v_Pending,
            Err(issue) if issue.kind() == io::ErrorKind::Interrupted => Event::v_Yield,
            Err(issue) => {
                error = Some(issue);
                Event::v_Failed
            }
        });
        match result {
            Event::v_Done => Poll::Ready(Ok(count)),
            Event::v_Pending => Poll::Pending,
            Event::v_Yield => {
                cx.waker().wake_by_ref();
                Poll::Pending
            }
            Event::v_Failed | Event::v_Rejected => {
                Poll::Ready(Err(rejection.or(error).expect("transport failure")))
            }
            Event::v_Truncated => Poll::Ready(Err(io::Error::new(
                io::ErrorKind::UnexpectedEof,
                "TLS handshake ended early",
            ))),
            Event::v_End | Event::v_More => Poll::Ready(Err(io::ErrorKind::UnexpectedEof.into())),
        }
    }
}

impl<T: AsyncRead + AsyncWrite + Unpin> AsyncRead for Stream<T> {
    fn poll_read(
        mut self: Pin<&mut Self>,
        cx: &mut Context<'_>,
        target: &mut ReadBuf<'_>,
    ) -> Poll<io::Result<()>> {
        if target.remaining() == 0 {
            return Poll::Ready(Ok(()));
        }
        self.drive(cx, Request::v_Read, &[], Some(target))
            .map_ok(|_| ())
    }
}

impl<T: AsyncRead + AsyncWrite + Unpin> AsyncWrite for Stream<T> {
    fn poll_write(
        mut self: Pin<&mut Self>,
        cx: &mut Context<'_>,
        bytes: &[u8],
    ) -> Poll<io::Result<usize>> {
        if self.closing {
            return Poll::Ready(Err(io::ErrorKind::BrokenPipe.into()));
        }
        if bytes.is_empty() {
            return Poll::Ready(Ok(0));
        }
        self.drive(cx, Request::v_Write, bytes, None)
    }

    fn poll_flush(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<io::Result<()>> {
        self.drive(cx, Request::v_Flush, &[], None).map_ok(|_| ())
    }

    fn poll_shutdown(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<io::Result<()>> {
        self.drive(cx, Request::v_Shutdown, &[], None)
            .map_ok(|_| ())
    }
}
