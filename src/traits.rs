use crate::{ByteReader, NbtParseError};

pub trait Decode: Sized {
    fn decode(reader: &mut ByteReader) -> Result<Self, NbtParseError>;
}

pub trait Encode {
    fn encode(self) -> Vec<u8>;
}
