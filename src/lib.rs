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
    pub fn parse_from_bytes(bytes: Vec<u8>, is_network_nbt: bool) -> Result<Self, NbtParseError> {
        let mut reader: ByteReader = bytes.into_iter();
        let root_tag_type_id = TypeIdType::decode(&mut reader)?;
        if root_tag_type_id != TypeId::Compound.to_u8() {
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
        vec.push(TypeId::Compound.to_u8());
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
            Self::Byte(_) => TypeId::Byte,
            Self::Short(_) => TypeId::Short,
            Self::Int(_) => TypeId::Int,
            Self::Long(_) => TypeId::Long,
            Self::Float(_) => TypeId::Float,
            Self::Double(_) => TypeId::Double,
            Self::String(_) => TypeId::String,
            Self::ByteArray(_) => TypeId::ByteArray,
            Self::IntArray(_) => TypeId::IntArray,
            Self::LongArray(_) => TypeId::LongArray,
            Self::List(_) => TypeId::List,
            Self::Compound(_) => TypeId::Compound,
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
    End = 0,
    Byte = 1,
    Short = 2,
    Int = 3,
    Long = 4,
    Float = 5,
    Double = 6,
    ByteArray = 7,
    String = 8,
    List = 9,
    Compound = 10,
    IntArray = 11,
    LongArray = 12,
}

impl TypeId {
    pub fn from_u8(x: u8) -> Option<Self> {
        Some(match x {
            0 => Self::End,
            1 => Self::Byte,
            2 => Self::Short,
            3 => Self::Int,
            4 => Self::Long,
            5 => Self::Float,
            6 => Self::Double,
            7 => Self::ByteArray,
            8 => Self::String,
            9 => Self::List,
            10 => Self::Compound,
            11 => Self::IntArray,
            12 => Self::LongArray,
            _ => return None,
        })
    }

    pub fn to_u8(&self) -> u8 {
        match self {
            Self::End => 0,
            Self::Byte => 1,
            Self::Short => 2,
            Self::Int => 3,
            Self::Long => 4,
            Self::Float => 5,
            Self::Double => 6,
            Self::ByteArray => 7,
            Self::String => 8,
            Self::List => 9,
            Self::Compound => 10,
            Self::IntArray => 11,
            Self::LongArray => 12,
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
