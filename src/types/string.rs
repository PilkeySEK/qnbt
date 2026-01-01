use crate::{
    NbtParseError,
    traits::{Decode, Encode},
    try_read,
};

impl Decode for String {
    fn decode(reader: &mut crate::ByteReader) -> Result<Self, crate::NbtParseError> {
        let length = u16::decode(reader)?;
        let mut str_bytes: Vec<u8> = Vec::new();
        for _ in 0..length {
            str_bytes.push(try_read(reader)?);
        }
        let Ok(utf8_bytes) = mutf8::mutf8_to_utf8(&str_bytes) else {
            return Err(NbtParseError::StringReadError);
        };
        match String::from_utf8(utf8_bytes.to_vec()) {
            Ok(s) => Ok(s),
            Err(_) => Err(NbtParseError::StringReadError),
        }
    }
}

impl Encode for String {
    fn encode(self) -> Vec<u8> {
        // if self.len() > u16::MAX as usize {
        //     panic!("String length cannot be encoded, as it is greater than {} (NBT only supports strings up to this length).", u16::MAX);
        // }
        let bytes = self.as_bytes();
        match mutf8::utf8_to_mutf8(bytes) {
            Ok(bytes) => {
                let mut bytes = bytes.to_vec();
                let mut final_arr = Vec::new();
                final_arr.append(&mut ((self.len() as i16).encode()));
                final_arr.append(&mut bytes);
                final_arr
            }
            Err(e) => panic!("Failed to encode string into mutf8: {}", e),
        }
    }
}
