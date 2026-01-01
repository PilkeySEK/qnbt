use crate::{
    NbtCompoundType, NbtList, NbtTag, TypeId,
    traits::{Decode, Encode},
};

impl Decode for NbtCompoundType {
    fn decode(reader: &mut crate::ByteReader) -> Result<Self, crate::NbtParseError> {
        let mut map = Self::new();
        loop {
            let Some(type_id) = TypeId::from_u8(u8::decode(reader)?) else {
                return Err(crate::NbtParseError::UnknownTypeId);
            };
            if type_id == TypeId::TagEnd {
                break;
            }
            let tag_name = String::decode(reader)?;
            map.insert(
                tag_name,
                match type_id {
                    TypeId::TagEnd => unreachable!(),
                    TypeId::TagByte => NbtTag::Byte(i8::decode(reader)?),
                    TypeId::TagShort => NbtTag::Short(i16::decode(reader)?),
                    TypeId::TagInt => NbtTag::Int(i32::decode(reader)?),
                    TypeId::TagLong => NbtTag::Long(i64::decode(reader)?),
                    TypeId::TagFloat => NbtTag::Float(f32::decode(reader)?),
                    TypeId::TagDouble => NbtTag::Double(f64::decode(reader)?),
                    TypeId::TagString => NbtTag::String(String::decode(reader)?),
                    TypeId::TagByteArray => NbtTag::ByteArray(<Vec<i8>>::decode(reader)?),
                    TypeId::TagIntArray => NbtTag::IntArray(<Vec<i32>>::decode(reader)?),
                    TypeId::TagLongArray => NbtTag::LongArray(<Vec<i64>>::decode(reader)?),
                    TypeId::TagList => NbtTag::List(NbtList::decode(reader)?),
                    TypeId::TagCompound => NbtTag::Compound(NbtCompoundType::decode(reader)?),
                },
            );
        }
        Ok(map)
    }
}

impl Encode for NbtCompoundType {
    fn encode(self) -> Vec<u8> {
        let mut vec = Vec::new();
        for elem in self {
            let type_id = elem.1.get_type_id();
            vec.push(type_id.to_u8());
            vec.append(&mut elem.0.encode());
            vec.append(&mut elem.1.encode());
        }
        vec.push(TypeId::TagEnd.to_u8());
        vec
    }
}
