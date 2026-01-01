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
            if type_id == TypeId::End {
                break;
            }
            let tag_name = String::decode(reader)?;
            map.insert(
                tag_name,
                match type_id {
                    TypeId::End => unreachable!(),
                    TypeId::Byte => NbtTag::Byte(i8::decode(reader)?),
                    TypeId::Short => NbtTag::Short(i16::decode(reader)?),
                    TypeId::Int => NbtTag::Int(i32::decode(reader)?),
                    TypeId::Long => NbtTag::Long(i64::decode(reader)?),
                    TypeId::Float => NbtTag::Float(f32::decode(reader)?),
                    TypeId::Double => NbtTag::Double(f64::decode(reader)?),
                    TypeId::String => NbtTag::String(String::decode(reader)?),
                    TypeId::ByteArray => NbtTag::ByteArray(<Vec<i8>>::decode(reader)?),
                    TypeId::IntArray => NbtTag::IntArray(<Vec<i32>>::decode(reader)?),
                    TypeId::LongArray => NbtTag::LongArray(<Vec<i64>>::decode(reader)?),
                    TypeId::List => NbtTag::List(NbtList::decode(reader)?),
                    TypeId::Compound => NbtTag::Compound(NbtCompoundType::decode(reader)?),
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
        vec.push(TypeId::End.to_u8());
        vec
    }
}
