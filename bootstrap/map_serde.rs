// SPDX-License-Identifier: GPL-3.0-only
// Serde's newtype protocol keeps the original Rust type name for host
// formats that distinguish a wrapper from its payload. The shared pointer
// is a runtime implementation detail, never part of the wire format.
fn rv_shared_value<'de, T: serde::Deserialize<'de>, D: serde::Deserializer<'de>>(
    name: &'static str,
    input: D,
) -> Result<Arc<T>, D::Error> {
    struct Wrapper<T>(&'static str, std::marker::PhantomData<T>);

    impl<'de, T: serde::Deserialize<'de>> serde::de::Visitor<'de> for Wrapper<T> {
        type Value = Arc<T>;

        fn expecting(&self, out: &mut std::fmt::Formatter) -> std::fmt::Result {
            write!(out, "tuple struct {}", self.0)
        }

        fn visit_newtype_struct<D: serde::Deserializer<'de>>(
            self,
            input: D,
        ) -> Result<Self::Value, D::Error> {
            T::deserialize(input).map(Arc::new)
        }

        fn visit_seq<A: serde::de::SeqAccess<'de>>(self, mut seq: A) -> Result<Self::Value, A::Error> {
            seq.next_element()?.map(Arc::new).ok_or_else(|| {
                let expected = format!("tuple struct {} with 1 element", self.0);
                serde::de::Error::invalid_length(0, &expected.as_str())
            })
        }
    }

    input.deserialize_newtype_struct(name, Wrapper(name, std::marker::PhantomData))
}

impl<T: serde::Serialize> serde::Serialize for RvList<T> {
    fn serialize<S: serde::Serializer>(&self, out: S) -> Result<S::Ok, S::Error> {
        out.serialize_newtype_struct("RvList", &*self.0)
    }
}

impl<'de, T: serde::Deserialize<'de>> serde::Deserialize<'de> for RvList<T> {
    fn deserialize<D: serde::Deserializer<'de>>(input: D) -> Result<Self, D::Error> {
        rv_shared_value("RvList", input).map(Self)
    }
}

impl<T: serde::Serialize> serde::Serialize for RvBox<T> {
    fn serialize<S: serde::Serializer>(&self, out: S) -> Result<S::Ok, S::Error> {
        out.serialize_newtype_struct("RvBox", &*self.0)
    }
}

impl<'de, T: serde::Deserialize<'de>> serde::Deserialize<'de> for RvBox<T> {
    fn deserialize<D: serde::Deserializer<'de>>(input: D) -> Result<Self, D::Error> {
        rv_shared_value("RvBox", input).map(Self)
    }
}

impl<T: Ord + serde::Serialize> serde::Serialize for RvSet<T> {
    fn serialize<S: serde::Serializer>(&self, out: S) -> Result<S::Ok, S::Error> {
        out.serialize_newtype_struct("RvSet", &*self.0)
    }
}

impl<'de, T: Ord + serde::Deserialize<'de>> serde::Deserialize<'de> for RvSet<T> {
    fn deserialize<D: serde::Deserializer<'de>>(input: D) -> Result<Self, D::Error> {
        rv_shared_value("RvSet", input).map(Self)
    }
}

impl<K: Ord + serde::Serialize, V: serde::Serialize> serde::Serialize for RvMap<K, V> {
    fn serialize<S: serde::Serializer>(&self, out: S) -> Result<S::Ok, S::Error> {
        out.serialize_newtype_struct("RvMap", &*self.0)
    }
}

// JSON data producers can use either an object or a sequence of typed key/value
// pairs, especially for sparse vectors with numeric keys. Decode both directly
// into the shared map without allocating an intermediate JSON document.
impl<'de, K: Ord + serde::Deserialize<'de>, V: serde::Deserialize<'de>> serde::Deserialize<'de>
    for RvMap<K, V>
{
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct MapVisitor<K, V>(std::marker::PhantomData<(K, V)>);
        impl<'de, K: Ord + serde::Deserialize<'de>, V: serde::Deserialize<'de>>
            serde::de::Visitor<'de> for MapVisitor<K, V>
        {
            type Value = RvMap<K, V>;
            fn expecting(&self, formatter: &mut std::fmt::Formatter) -> std::fmt::Result {
                formatter.write_str("a map or a sequence of key/value pairs")
            }
            fn visit_map<A: serde::de::MapAccess<'de>>(
                self,
                mut access: A,
            ) -> Result<Self::Value, A::Error> {
                let mut items = std::collections::BTreeMap::new();
                while let Some((key, value)) = access.next_entry()? {
                    items.insert(key, value);
                }
                Ok(RvMap(Arc::new(items)))
            }
            fn visit_seq<A: serde::de::SeqAccess<'de>>(
                self,
                mut access: A,
            ) -> Result<Self::Value, A::Error> {
                let mut items = std::collections::BTreeMap::new();
                while let Some((key, value)) = access.next_element()? {
                    if items.insert(key, value).is_some() {
                        return Err(serde::de::Error::custom(
                            "duplicate key in map entry sequence",
                        ));
                    }
                }
                Ok(RvMap(Arc::new(items)))
            }
        }
        let visitor = MapVisitor(std::marker::PhantomData);
        if deserializer.is_human_readable() {
            deserializer.deserialize_any(visitor)
        } else {
            deserializer.deserialize_map(visitor)
        }
    }
}

// Serde does not supply blanket array instances for every const length.
impl<T: serde::Serialize, const N: usize> serde::Serialize for RvArray<T, N> {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        self.0.as_slice().serialize(serializer)
    }
}

impl<'de, T: serde::Deserialize<'de>, const N: usize> serde::Deserialize<'de> for RvArray<T, N> {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let items = Vec::<T>::deserialize(deserializer)?;
        let fields = items.try_into().map_err(|values: Vec<T>| {
            serde::de::Error::custom(format!("expected {N} array elements, got {}", values.len()))
        })?;
        Ok(Self(fields))
    }
}
