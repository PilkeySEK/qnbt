use crate::{traits::{Decode, Encode}, try_read};

impl Encode for i8 {
    #[inline]
    fn encode(self) -> Vec<u8> {
        self.to_be_bytes().to_vec()
    }
}

impl Decode for i8 {
    #[inline]
    fn decode(reader: &mut crate::ByteReader) -> Result<Self, crate::NbtParseError> {
        Ok(Self::from_be_bytes([try_read(reader)?]))
    }
}

impl Encode for u8 {
    #[inline]
    fn encode(self) -> Vec<u8> {
        self.to_be_bytes().to_vec()
    }
}

impl Decode for u8 {
    #[inline]
    fn decode(reader: &mut crate::ByteReader) -> Result<Self, crate::NbtParseError> {
        Ok(Self::from_be_bytes([try_read(reader)?]))
    }
}

impl Encode for i16 {
    #[inline]
    fn encode(self) -> Vec<u8> {
        self.to_be_bytes().to_vec()
    }
}

impl Decode for i16 {
    #[inline]
    fn decode(reader: &mut crate::ByteReader) -> Result<Self, crate::NbtParseError> {
        Ok(Self::from_be_bytes([
            try_read(reader)?,
            try_read(reader)?,
        ]))
    }
}

impl Encode for u16 {
    #[inline]
    fn encode(self) -> Vec<u8> {
        self.to_be_bytes().to_vec()
    }
}

impl Decode for u16 {
    #[inline]
    fn decode(reader: &mut crate::ByteReader) -> Result<Self, crate::NbtParseError> {
        Ok(Self::from_be_bytes([
            try_read(reader)?,
            try_read(reader)?,
        ]))
    }
}

impl Encode for i32 {
    #[inline]
    fn encode(self) -> Vec<u8> {
        self.to_be_bytes().to_vec()
    }
}

impl Decode for i32 {
    #[inline]
    fn decode(reader: &mut crate::ByteReader) -> Result<Self, crate::NbtParseError> {
        Ok(Self::from_be_bytes([
            try_read(reader)?,
            try_read(reader)?,
            try_read(reader)?,
            try_read(reader)?,
        ]))
    }
}

impl Encode for i64 {
    #[inline]
    fn encode(self) -> Vec<u8> {
        self.to_be_bytes().to_vec()
    }
}

impl Decode for i64 {
    #[inline]
    fn decode(reader: &mut crate::ByteReader) -> Result<Self, crate::NbtParseError> {
        Ok(Self::from_be_bytes([
            try_read(reader)?,
            try_read(reader)?,
            try_read(reader)?,
            try_read(reader)?,
            try_read(reader)?,
            try_read(reader)?,
            try_read(reader)?,
            try_read(reader)?,
        ]))
    }
}

impl Encode for f32 {
    #[inline]
    fn encode(self) -> Vec<u8> {
        self.to_be_bytes().to_vec()
    }
}

impl Decode for f32 {
    #[inline]
    fn decode(reader: &mut crate::ByteReader) -> Result<Self, crate::NbtParseError> {
        Ok(Self::from_be_bytes([
            try_read(reader)?,
            try_read(reader)?,
            try_read(reader)?,
            try_read(reader)?,
        ]))
    }
}

impl Encode for f64 {
    #[inline]
    fn encode(self) -> Vec<u8> {
        self.to_be_bytes().to_vec()
    }
}

impl Decode for f64 {
    #[inline]
    fn decode(reader: &mut crate::ByteReader) -> Result<Self, crate::NbtParseError> {
        Ok(Self::from_be_bytes([
            try_read(reader)?,
            try_read(reader)?,
            try_read(reader)?,
            try_read(reader)?,
            try_read(reader)?,
            try_read(reader)?,
            try_read(reader)?,
            try_read(reader)?,
        ]))
    }
}