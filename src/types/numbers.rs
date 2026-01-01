use crate::{traits::{Decode, Encode}, try_read};

impl Encode for i8 {
    fn encode(self) -> Vec<u8> {
        self.to_be_bytes().to_vec()
    }
}

impl Decode for i8 {
    fn decode(reader: &mut crate::ByteReader) -> Result<Self, crate::NbtParseError> {
        Ok(Self::from_be_bytes([try_read(reader)?]))
    }
}

impl Encode for u8 {
    fn encode(self) -> Vec<u8> {
        self.to_be_bytes().to_vec()
    }
}

impl Decode for u8 {
    fn decode(reader: &mut crate::ByteReader) -> Result<Self, crate::NbtParseError> {
        Ok(Self::from_be_bytes([try_read(reader)?]))
    }
}

impl Encode for i16 {
    fn encode(self) -> Vec<u8> {
        self.to_be_bytes().to_vec()
    }
}

impl Decode for i16 {
    fn decode(reader: &mut crate::ByteReader) -> Result<Self, crate::NbtParseError> {
        Ok(Self::from_be_bytes([
            try_read(reader)?,
            try_read(reader)?,
        ]))
    }
}

impl Encode for u16 {
    fn encode(self) -> Vec<u8> {
        self.to_be_bytes().to_vec()
    }
}

impl Decode for u16 {
    fn decode(reader: &mut crate::ByteReader) -> Result<Self, crate::NbtParseError> {
        Ok(Self::from_be_bytes([
            try_read(reader)?,
            try_read(reader)?,
        ]))
    }
}

impl Encode for i32 {
    fn encode(self) -> Vec<u8> {
        self.to_be_bytes().to_vec()
    }
}

impl Decode for i32 {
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
    fn encode(self) -> Vec<u8> {
        self.to_be_bytes().to_vec()
    }
}

impl Decode for i64 {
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
    fn encode(self) -> Vec<u8> {
        self.to_be_bytes().to_vec()
    }
}

impl Decode for f32 {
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
    fn encode(self) -> Vec<u8> {
        self.to_be_bytes().to_vec()
    }
}

impl Decode for f64 {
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