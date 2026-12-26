// SPDX-License-Identifier: GPL-3.0-only
// A container owns values of a single concrete RustV type. Reuse its
// existing storage for iteration and construct each typed child once.
use crate::{RvArray, RvBox, RvMap, RvSet};
use std::{collections::BTreeMap, sync::Arc};

fn sequence<'a, T: Pack + 'a>(values: impl Iterator<Item = &'a T>) -> Written {
    Ok(Item::v_Array(RvList::new(
        values.map(Pack::pack).collect::<Result<Vec<_>, _>>()?,
    )))
}

fn list<T: Unpack>(input: Reader) -> Decoded<Vec<T>> {
    let mut items = Vec::new();
    let end = input.sequence("list", u64::MAX, |_, child| {
        let (value, end) = T::unpack(child)?;
        items.push(value);
        Ok(end)
    })?;
    Ok((items, end))
}

impl<T: Pack> Pack for RvList<T> {
    fn pack(&self) -> Written {
        sequence(self.as_slice().iter())
    }
}

impl<T: Unpack> Unpack for RvList<T> {
    fn unpack(input: Reader) -> Decoded<Self> {
        let (items, end) = list(input)?;
        Ok((Self::from_vec(items), end))
    }
}

impl<T: Pack> Pack for RvBox<T> {
    fn pack(&self) -> Written {
        self.0.pack()
    }
}

impl<T: Unpack> Unpack for RvBox<T> {
    fn unpack(input: Reader) -> Decoded<Self> {
        let (item, end) = T::unpack(input)?;
        Ok((Self(Arc::new(item)), end))
    }
}

impl<T: Pack, const N: usize> Pack for RvArray<T, N> {
    fn pack(&self) -> Written {
        sequence(self.0.iter())
    }
}

impl<T: Unpack, const N: usize> Unpack for RvArray<T, N> {
    fn unpack(input: Reader) -> Decoded<Self> {
        let (items, end) = list(input)?;
        let items = items.try_into().map_err(|v: Vec<T>| {
            rv::rv__bind_issue(
                end,
                format!("expected {N} array elements, got {}", v.len()),
                false,
            )
        })?;
        Ok((Self(items), end))
    }
}

impl<T: Pack + Ord> Pack for RvSet<T> {
    fn pack(&self) -> Written {
        sequence(self.0.iter())
    }
}

impl<T: Unpack + Ord> Unpack for RvSet<T> {
    fn unpack(input: Reader) -> Decoded<Self> {
        let (items, end) = list(input)?;
        Ok((Self(Arc::new(items.into_iter().collect())), end))
    }
}

impl Pack for Arc<[u8]> {
    fn pack(&self) -> Written {
        sequence(self.iter())
    }
}

impl Unpack for Arc<[u8]> {
    fn unpack(input: Reader) -> Decoded<Self> {
        let (items, end) = list::<u8>(input)?;
        Ok((Arc::from(items), end))
    }
}

impl<K: Ord + Pack, V: Pack> Pack for RvMap<K, V> {
    fn pack(&self) -> Written {
        let mut output = Object::new();
        for (key, value) in self.as_map() {
            let name = match key.pack()? {
                Item::v_String(key) => key,
                Item::v_Flag(key) => key.to_string(),
                Item::v_Unsigned(key) => key.to_string(),
                Item::v_Signed(key) => key.to_string(),
                _ => return Err("unsupported record key".into()),
            };
            output.0.push((name, value.pack()?));
        }
        output.finish()
    }
}

impl<K: Ord + Unpack, V: Unpack> Unpack for RvMap<K, V> {
    fn unpack(input: Reader) -> Decoded<Self> {
        let mut map = BTreeMap::new();
        let mut key = None;
        let end = status(rv::rv__bind_entries(input.0, |is_key, named, input| {
            let child = Reader(input);
            if is_key {
                return (complete(child.slot(&mut key)), false);
            }
            let pair = if named {
                V::unpack(child)
                    .map(|(value, end)| ((key.take().expect("key before value"), value), end))
            } else {
                <(K, V)>::unpack(child)
            };
            match pair {
                Ok(((k, v), end)) => (rv::rv__bind_ok(end), map.insert(k, v).is_some()),
                Err(report) => (report, false),
            }
        }))?;
        Ok((Self(Arc::new(map)), end))
    }
}

impl<T: Pack, E: Pack> Pack for Result<T, E> {
    fn pack(&self) -> Written {
        let mut row = Object::new();
        match self {
            Ok(v) => row.field("Ok", v)?,
            Err(e) => row.field("Err", e)?,
        }
        row.finish()
    }
}

impl<T: Unpack, E: Unpack> Unpack for Result<T, E> {
    fn unpack(input: Reader) -> Decoded<Self> {
        let mut outcome = None;
        let end = status(rv::rv__bind_result(input.0, |ok, input| {
            let child = Reader(input);
            let pair = if ok {
                T::unpack(child).map(|(v, end)| (Ok(v), end))
            } else {
                E::unpack(child).map(|(v, end)| (Err(v), end))
            };
            complete(pair.map(|(value, end)| {
                outcome = Some(value);
                end
            }))
        }))?;
        Ok((outcome.expect("result payload"), end))
    }
}

macro_rules! tuple {
    ($count:literal; $($i:tt $ty:ident $slot:ident),+) => {
        impl<$($ty: Pack),+> Pack for ($($ty,)+) {
            fn pack(&self) -> Written {
                Ok(Item::v_Array(RvList::new(vec![$(self.$i.pack()?),+])))
            }
        }

        impl<$($ty: Unpack),+> Unpack for ($($ty,)+) {
            fn unpack(input: Reader) -> Decoded<Self> {
                $(let mut $slot = None;)+
                let label = concat!("a tuple of size ",stringify!($count));
                let end = input.sequence(label,$count,|i, child| match i {
                    $($i => child.slot(&mut $slot),)+
                    _ => unreachable!(),
                })?;
                let missing = |i| rv::rv__bind_issue(end,format!("invalid length {i}, expected {label}"),false);
                Ok((($($slot.ok_or_else(|| missing($i))?,)+),end))
            }
        }
    };
}

tuple!(1; 0 A a);
tuple!(2; 0 A a, 1 B b);
tuple!(3; 0 A a, 1 B b, 2 C c);
tuple!(4; 0 A a, 1 B b, 2 C c, 3 D d);
tuple!(5; 0 A a, 1 B b, 2 C c, 3 D d, 4 E e);
tuple!(6; 0 A a, 1 B b, 2 C c, 3 D d, 4 E e, 5 F f);
tuple!(7; 0 A a, 1 B b, 2 C c, 3 D d, 4 E e, 5 F f, 6 G g);
tuple!(8; 0 A a, 1 B b, 2 C c, 3 D d, 4 E e, 5 F f, 6 G g, 7 H h);
tuple!(9; 0 A a, 1 B b, 2 C c, 3 D d, 4 E e, 5 F f, 6 G g, 7 H h, 8 I i);
tuple!(10; 0 A a, 1 B b, 2 C c, 3 D d, 4 E e, 5 F f, 6 G g, 7 H h, 8 I i, 9 J j);
tuple!(11; 0 A a, 1 B b, 2 C c, 3 D d, 4 E e, 5 F f, 6 G g, 7 H h, 8 I i, 9 J j, 10 K k);
tuple!(12; 0 A a, 1 B b, 2 C c, 3 D d, 4 E e, 5 F f, 6 G g, 7 H h, 8 I i, 9 J j, 10 K k, 11 L l);
tuple!(13; 0 A a, 1 B b, 2 C c, 3 D d, 4 E e, 5 F f, 6 G g, 7 H h, 8 I i, 9 J j, 10 K k, 11 L l, 12 M m);
tuple!(14; 0 A a, 1 B b, 2 C c, 3 D d, 4 E e, 5 F f, 6 G g, 7 H h, 8 I i, 9 J j, 10 K k, 11 L l, 12 M m, 13 N n);
tuple!(15; 0 A a, 1 B b, 2 C c, 3 D d, 4 E e, 5 F f, 6 G g, 7 H h, 8 I i, 9 J j, 10 K k, 11 L l, 12 M m, 13 N n, 14 O o);
tuple!(16; 0 A a, 1 B b, 2 C c, 3 D d, 4 E e, 5 F f, 6 G g, 7 H h, 8 I i, 9 J j, 10 K k, 11 L l, 12 M m, 13 N n, 14 O o, 15 P p);
