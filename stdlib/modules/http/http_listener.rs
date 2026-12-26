// SPDX-License-Identifier: GPL-3.0-only
//! One buffered HTTP exchange. The streaming codec owns request parsing,
//! limits, response framing and the policy for informational replies.
use super::http_stream::{rv__Phase, rv__decoder, rv__listener_feed, rv__reply_head, Request};
use rustv_std::RvList;
use std::io;
use std::time::{SystemTime, UNIX_EPOCH};
use crate::net::{write_parts, WriteEnd};
use tokio::io::AsyncReadExt;
use tokio::net::TcpStream;

// The optional client is compiled separately against this SDK.
// Keep the transport's write modes private to rustv_modules.
pub async fn write_request<W: tokio::io::AsyncWrite + Unpin + Send + ?Sized>(
    stream: &mut W,
    head: &[u8],
    body: &[u8],
) -> io::Result<()> {
    write_parts(stream, head, body, WriteEnd::v_Flush).await
}

pub struct Input {
    pub request: Result<Request, u64>,
    pub head: bool,
    pub legacy: bool,
}

pub async fn read(stream: &mut TcpStream, limit: u64, local: u16) -> io::Result<Input> {
    let mut decoder = rv__decoder(limit, true, u64::from(local)).await;
    let mut buf = vec![0; 16 * 1024];
    loop {
        let count = stream.read(&mut buf).await?;
        if count == 0 {
            return Ok(Input {
                request: Err(400),
                head: decoder.p_request.p_method == "HEAD",
                legacy: decoder.p_peer.p_legacy,
            });
        }
        decoder = match rv__listener_feed(decoder, buf[..count].into()).await {
            Err((status, head, legacy)) => {
                return Ok(Input {
                    request: Err(status),
                    head,
                    legacy,
                })
            }
            Ok(next) => next,
        };
        if decoder.p_phase == rv__Phase::v_Done {
            return Ok(Input {
                head: decoder.p_request.p_method == "HEAD",
                legacy: decoder.p_peer.p_legacy,
                request: Ok(decoder.p_request),
            });
        }
        if decoder.p_peer.p_expect {
            decoder.p_peer.p_expect = false;
            write_parts(stream, b"HTTP/1.1 100 Continue\r\n\r\n", &[], WriteEnd::v_Keep).await?;
        }
    }
}

pub async fn write(
    stream: &mut TcpStream,
    head: bool,
    legacy: bool,
    status: u64,
    media: String,
    fields: RvList<(String, String)>,
    body: &[u8],
) -> io::Result<()> {
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs();
    let headers = rv__reply_head(
        status,
        media,
        fields,
        false,
        body.len() as u64,
        now,
        legacy,
        true,
    )
    .await
    .map_err(io::Error::other)?;
    let payload = if head { &[][..] } else { body };
    write_parts(stream, &headers, payload, WriteEnd::v_Shutdown).await
}
