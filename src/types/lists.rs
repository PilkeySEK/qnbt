use crate::{
    NbtList, NbtParseError, TypeId, TypeIdType,
    traits::{Decode, Encode},
};

impl Encode for Vec<i32> {
    fn encode(self) -> Vec<u8> {
        let mut bytes = (self.len() as i32).encode();
        for elem in self {
            bytes.append(&mut elem.encode());
        }
        bytes
    }
}

impl Decode for Vec<i32> {
    fn decode(reader: &mut crate::ByteReader) -> Result<Self, crate::NbtParseError> {
        let len = i32::decode(reader)?;
        let mut vec: Self = Self::new();
        for _ in 0..len {
            vec.push(i32::decode(reader)?);
        }
        Ok(vec)
    }
}

impl Encode for Vec<i8> {
    fn encode(self) -> Vec<u8> {
        let mut bytes = (self.len() as i32).encode();
        for elem in self {
            bytes.append(&mut elem.encode());
        }
        bytes
    }
}

impl Decode for Vec<i8> {
    fn decode(reader: &mut crate::ByteReader) -> Result<Self, crate::NbtParseError> {
        let len = i32::decode(reader)?;
        let mut vec: Self = Self::new();
        for _ in 0..len {
            vec.push(i8::decode(reader)?);
        }
        Ok(vec)
    }
}

impl Encode for Vec<i64> {
    fn encode(self) -> Vec<u8> {
        let mut bytes = (self.len() as i32).encode();
        for elem in self {
            bytes.append(&mut elem.encode());
        }
        bytes
    }
}

impl Decode for Vec<i64> {
    fn decode(reader: &mut crate::ByteReader) -> Result<Self, crate::NbtParseError> {
        let len = i32::decode(reader)?;
        let mut vec: Self = Self::new();
        for _ in 0..len {
            vec.push(i64::decode(reader)?);
        }
        Ok(vec)
    }
}

impl Encode for NbtList {
    fn encode(self) -> Vec<u8> {
        fn create_type_id_prefixed_list<T: Encode>(type_id: TypeId, list: Vec<T>) -> Vec<u8> {
            let mut final_vec = Vec::new();
            final_vec.append(&mut type_id.to_u8().encode());
            final_vec.append(&mut (list.len() as i32).encode());
            for elem in list {
                final_vec.append(&mut elem.encode());
            }
            final_vec
        }

        match self {
            Self::Byte(list) => create_type_id_prefixed_list(TypeId::TagByte, list),
            Self::Short(list) => create_type_id_prefixed_list(TypeId::TagShort, list),
            Self::Int(list) => create_type_id_prefixed_list(TypeId::TagInt, list),
            Self::Long(list) => create_type_id_prefixed_list(TypeId::TagLong, list),
            Self::Float(list) => create_type_id_prefixed_list(TypeId::TagFloat, list),
            Self::Double(list) => create_type_id_prefixed_list(TypeId::TagDouble, list),
            Self::String(list) => create_type_id_prefixed_list(TypeId::TagString, list),
            Self::ByteArray(list) => create_type_id_prefixed_list(TypeId::TagByteArray, list),
            Self::IntArray(list) => create_type_id_prefixed_list(TypeId::TagIntArray, list),
            Self::LongArray(list) => create_type_id_prefixed_list(TypeId::TagLongArray, list),
            Self::List(list) => create_type_id_prefixed_list(TypeId::TagList, list),
            Self::Compound(list) => create_type_id_prefixed_list(TypeId::TagCompound, list),
            Self::End => create_type_id_prefixed_list(TypeId::TagEnd, Vec::<u8>::new()),
        }
    }
}

impl Decode for NbtList {
    fn decode(reader: &mut crate::ByteReader) -> Result<Self, crate::NbtParseError> {
        fn decode_list<T: Decode>(
            length: i32,
            reader: &mut crate::ByteReader,
        ) -> Result<Vec<T>, NbtParseError> {
            let mut vec = Vec::new();
            for _ in 0..length {
                vec.push(T::decode(reader)?);
            }
            Ok(vec)
        }
        let Some(type_id) = TypeId::from_u8(TypeIdType::decode(reader)?) else {
            return Err(crate::NbtParseError::UnknownTypeId);
        };
        let mut length = i32::decode(reader)?;
        if length < 0 {
            length = 0;
        }
        match type_id {
            TypeId::TagEnd => Ok(Self::End), // possible TODO: handle the case where the length is > 0
            TypeId::TagByte => Ok(Self::Byte(decode_list(length, reader)?)),
            TypeId::TagShort => Ok(Self::Short(decode_list(length, reader)?)),
            TypeId::TagInt => Ok(Self::Int(decode_list(length, reader)?)),
            TypeId::TagLong => Ok(Self::Long(decode_list(length, reader)?)),
            TypeId::TagFloat => Ok(Self::Float(decode_list(length, reader)?)),
            TypeId::TagDouble => Ok(Self::Double(decode_list(length, reader)?)),
            TypeId::TagString => Ok(Self::String(decode_list(length, reader)?)),
            TypeId::TagByteArray => Ok(Self::ByteArray(decode_list(length, reader)?)),
            TypeId::TagIntArray => Ok(Self::IntArray(decode_list(length, reader)?)),
            TypeId::TagLongArray => Ok(Self::LongArray(decode_list(length, reader)?)),
            TypeId::TagList => Ok(Self::List(decode_list(length, reader)?)),
            TypeId::TagCompound => Ok(Self::Compound(decode_list(length, reader)?)),
        }
    }
}
