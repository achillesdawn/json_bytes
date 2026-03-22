use std::marker::PhantomData;

use eyre::Context;
use serde::Deserialize;

pub struct JsonBytes<T> {
    b: bytes::Bytes,
    _phantom: PhantomData<T>,
}

impl<T> JsonBytes<T> {
    pub fn new(b: bytes::Bytes) -> Self {
        JsonBytes {
            b,
            _phantom: PhantomData,
        }
    }

    pub fn to_json<'a>(&'a self) -> eyre::Result<T>
    where
        T: Deserialize<'a>,
    {
        let mut d = serde_json::Deserializer::from_slice(&self.b);

        serde_path_to_error::deserialize(&mut d).wrap_err("could not deserialize")
    }

    pub fn as_value(&self) -> eyre::Result<serde_json::Value> {
        serde_json::from_slice(&self.b).wrap_err("could not deserialize into value")
    }
}
