#![cfg(feature = "derive")]

//! An unknown enum variant in an optional field is skipped as a whole.

use minicbor::{Decode, Encode};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Encode, Decode)]
#[cbor(index_only)]
enum IndexOnlyV1 {
    #[n(0)] A,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Encode, Decode)]
#[cbor(index_only)]
enum IndexOnlyV2 {
    #[n(0)] A,
    #[n(1)] B,
}

#[derive(Debug, Clone, PartialEq, Eq, Encode, Decode)]
#[cbor(flat)]
enum FlatV1 {
    #[n(0)] A(#[n(0)] u8),
}

#[derive(Debug, Clone, PartialEq, Eq, Encode, Decode)]
#[cbor(flat)]
enum FlatV2 {
    #[n(0)] A(#[n(0)] u8),
    #[n(1)] B(#[n(0)] u8, #[n(1)] u8, #[n(2)] u8),
}

#[derive(Debug, Clone, PartialEq, Eq, Encode, Decode)]
struct InnerV1 {
    #[n(0)] kind: IndexOnlyV1,
    #[n(1)] value: u8,
    #[n(2)] extra: u8,
}

#[derive(Debug, Clone, PartialEq, Eq, Encode, Decode)]
struct InnerV2 {
    #[n(0)] kind: IndexOnlyV2,
    #[n(1)] value: u8,
    #[n(2)] extra: u8,
}

#[derive(Debug, Clone, PartialEq, Eq, Encode, Decode)]
#[cbor(map)]
struct Old<T> {
    #[n(0)] item: Option<T>,
    #[n(1)] after: Option<u8>,
}

#[derive(Debug, Clone, PartialEq, Eq, Encode, Decode)]
#[cbor(map)]
struct New<T> {
    #[n(0)] item: Option<T>,
    #[n(1)] after: Option<u8>,
}

#[derive(Debug, Clone, PartialEq, Eq, Encode, Decode)]
struct OldArray<T> {
    #[n(0)] item: Option<T>,
    #[n(1)] after: Option<u8>,
}

#[derive(Debug, Clone, PartialEq, Eq, Encode, Decode)]
struct NewArray<T> {
    #[n(0)] item: Option<T>,
    #[n(1)] after: Option<u8>,
}

#[test]
fn index_only_in_map() {
    let bytes = minicbor::to_vec(New { item: Some(IndexOnlyV2::B), after: Some(7) }).unwrap();
    let old: Old<IndexOnlyV1> = minicbor::decode(&bytes).unwrap();
    assert_eq!(old, Old { item: None, after: Some(7) })
}

#[test]
fn index_only_in_array() {
    let bytes = minicbor::to_vec(NewArray { item: Some(IndexOnlyV2::B), after: Some(7) }).unwrap();
    let old: OldArray<IndexOnlyV1> = minicbor::decode(&bytes).unwrap();
    assert_eq!(old, OldArray { item: None, after: Some(7) })
}

#[test]
fn flat_in_map() {
    let bytes = minicbor::to_vec(New { item: Some(FlatV2::B(1, 2, 3)), after: Some(7) }).unwrap();
    let old: Old<FlatV1> = minicbor::decode(&bytes).unwrap();
    assert_eq!(old, Old { item: None, after: Some(7) })
}

#[test]
fn nested_in_map() {
    let new = New { item: Some(InnerV2 { kind: IndexOnlyV2::B, value: 3, extra: 4 }), after: Some(7) };
    let bytes = minicbor::to_vec(new).unwrap();
    let old: Old<InnerV1> = minicbor::decode(&bytes).unwrap();
    assert_eq!(old, Old { item: None, after: Some(7) })
}
