use std::{collections::HashMap, vec::IntoIter};

use crate::traits::{Decode, Encode};

mod traits;
mod types;

type TypeIdType = u8;
type ByteReader = IntoIter<u8>;
pub type NbtCompoundType = HashMap<String, NbtTag>;

#[inline]
fn try_read(reader: &mut ByteReader) -> Result<u8, NbtParseError> {
    match reader.next() {
        Some(v) => Ok(v),
        None => Err(NbtParseError::UnexpectedEof),
    }
}

#[derive(Debug)]
pub enum NbtParseError {
    StringReadError,
    UnexpectedEof,
    UnknownTypeId,
    UnexpectedTypeId,
}

#[derive(Debug)]
pub struct Nbt {
    root_compound_name: Option<String>,
    root_compound: NbtCompoundType,
}

impl Nbt {
    pub fn parse_from_bytes(
        bytes: Vec<u8>,
        is_network_nbt: bool,
    ) -> Result<Self, NbtParseError> {
        let mut reader: ByteReader = bytes.into_iter();
        let root_tag_type_id = TypeIdType::decode(&mut reader)?;
        if root_tag_type_id != TypeId::TagCompound.to_u8() {
            return Err(NbtParseError::UnexpectedTypeId);
        }
        let root_tag_name = if is_network_nbt {
                None
            } else {
                Some(String::decode(&mut reader)?)
            };
        Ok(Self {
            root_compound_name: root_tag_name,
            root_compound: NbtCompoundType::decode(&mut reader)?,
        })
    }

    #[inline]
    pub fn get_root_compound(&mut self) -> &mut NbtCompoundType {
        &mut self.root_compound
    }

    #[inline]
    pub fn get_root_compound_name(&self) -> Option<&String> {
        match &self.root_compound_name {
            Some(s) => Some(s),
            None => None,
        }
    }

    pub fn encode(root: NbtCompoundType, is_network_nbt: bool, root_name: String) -> Vec<u8> {
        let mut vec = Vec::new();
        vec.push(TypeId::TagCompound.to_u8());
        if !is_network_nbt {
            vec.append(&mut root_name.encode());
        }
        vec.append(&mut root.encode());
        vec
    }
}

#[derive(Debug)]
pub enum NbtTag {
    Byte(i8),
    Short(i16),
    Int(i32),
    Long(i64),
    Float(f32),
    Double(f64),
    String(String),
    ByteArray(Vec<i8>),
    IntArray(Vec<i32>),
    LongArray(Vec<i64>),
    List(NbtList),
    Compound(NbtCompoundType),
}

impl NbtTag {
    pub(crate) fn get_type_id(&self) -> TypeId {
        match self {
            Self::Byte(_) => TypeId::TagByte,
            Self::Short(_) => TypeId::TagShort,
            Self::Int(_) => TypeId::TagInt,
            Self::Long(_) => TypeId::TagLong,
            Self::Float(_) => TypeId::TagFloat,
            Self::Double(_) => TypeId::TagDouble,
            Self::String(_) => TypeId::TagString,
            Self::ByteArray(_) => TypeId::TagByteArray,
            Self::IntArray(_) => TypeId::TagIntArray,
            Self::LongArray(_) => TypeId::TagLongArray,
            Self::List(_) => TypeId::TagList,
            Self::Compound(_) => TypeId::TagCompound,
        }
    }
}

impl Encode for NbtTag {
    fn encode(self) -> Vec<u8> {
        match self {
            Self::Byte(tag) => tag.encode(),
            Self::Short(tag) => tag.encode(),
            Self::Int(tag) => tag.encode(),
            Self::Long(tag) => tag.encode(),
            Self::Float(tag) => tag.encode(),
            Self::Double(tag) => tag.encode(),
            Self::String(tag) => tag.encode(),
            Self::ByteArray(tag) => tag.encode(),
            Self::IntArray(tag) => tag.encode(),
            Self::LongArray(tag) => tag.encode(),
            Self::List(tag) => tag.encode(),
            Self::Compound(tag) => tag.encode(),
        }
    }
}

#[derive(Debug)]
pub enum NbtList {
    /// This is the special TAG_End tag, it may only occur as a list TypeId when the length is 0 or negative.
    End,
    Byte(Vec<i8>),
    Short(Vec<i16>),
    Int(Vec<i32>),
    Long(Vec<i64>),
    Float(Vec<f32>),
    Double(Vec<f64>),
    String(Vec<String>),
    ByteArray(Vec<Vec<i8>>),
    IntArray(Vec<Vec<i32>>),
    LongArray(Vec<Vec<i64>>),
    List(Vec<NbtList>),
    Compound(Vec<NbtCompoundType>),
}

#[derive(PartialEq, Eq)]
enum TypeId {
    TagEnd = 0,
    TagByte = 1,
    TagShort = 2,
    TagInt = 3,
    TagLong = 4,
    TagFloat = 5,
    TagDouble = 6,
    TagByteArray = 7,
    TagString = 8,
    TagList = 9,
    TagCompound = 10,
    TagIntArray = 11,
    TagLongArray = 12,
}

impl TypeId {
    pub fn from_u8(x: u8) -> Option<Self> {
        Some(match x {
            0 => Self::TagEnd,
            1 => Self::TagByte,
            2 => Self::TagShort,
            3 => Self::TagInt,
            4 => Self::TagLong,
            5 => Self::TagFloat,
            6 => Self::TagDouble,
            7 => Self::TagByteArray,
            8 => Self::TagString,
            9 => Self::TagList,
            10 => Self::TagCompound,
            11 => Self::TagIntArray,
            12 => Self::TagLongArray,
            _ => return None,
        })
    }

    pub fn to_u8(self) -> u8 {
        match self {
            Self::TagEnd => 0,
            Self::TagByte => 1,
            Self::TagShort => 2,
            Self::TagInt => 3,
            Self::TagLong => 4,
            Self::TagFloat => 5,
            Self::TagDouble => 6,
            Self::TagByteArray => 7,
            Self::TagString => 8,
            Self::TagList => 9,
            Self::TagCompound => 10,
            Self::TagIntArray => 11,
            Self::TagLongArray => 12,
        }
    }
}


// these tests dont actually test anything, i just used them to print the result of parsing bigtest.nbt and hello_world.nbt
// #[cfg(test)]
// mod tests {
//     use std::fs;
// 
//     use super::*;
// 
//     #[test]
//     fn hello_world_nbt() {
//         let bytes = fs::read("hello_world.nbt").unwrap();
//         println!("{:?}", Nbt::parse_from_bytes(bytes, false));
//     }
// 
//     #[test]
//     fn big_test_nbt() {
//         let bytes = fs::read("bigtest.nbt").unwrap();
//         println!("{:?}", Nbt::parse_from_bytes(bytes, false));
//     }
// }