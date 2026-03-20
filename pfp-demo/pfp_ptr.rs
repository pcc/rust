#![feature(core_intrinsics)]
#![feature(extern_types)]
#![feature(pfp_name)]
#![allow(internal_features)]

use std::intrinsics;
use std::marker::PhantomData;

extern "C" {
    #[pfp_name = "vector::begin"]
    type vector_begin;
    #[pfp_name = "vector::end"]
    type vector_end;
}

struct CxxMutPtr<Pointee, FieldTy> {
    ptr: usize,
    _marker1: PhantomData<Pointee>,
    _marker2: PhantomData<FieldTy>,
}

impl<Pointee, FieldTy> From<*mut Pointee> for CxxMutPtr<Pointee, FieldTy> {
    fn from(ptr: *mut Pointee) -> Self {
        Self {
            ptr: intrinsics::encode_protected_field_ptr::<FieldTy>(ptr.addr()),
            _marker1: PhantomData,
            _marker2: PhantomData,
        }
    }
}

impl<Pointee, FieldTy> Clone for CxxMutPtr<Pointee, FieldTy> {
    fn clone(&self) -> Self {
        Self { ptr: self.ptr, _marker1: PhantomData, _marker2: PhantomData }
    }
}

impl<Pointee, FieldTy> Copy for CxxMutPtr<Pointee, FieldTy> {}

impl<Pointee, FieldTy> From<CxxMutPtr<Pointee, FieldTy>> for *mut Pointee {
    fn from(ptr: CxxMutPtr<Pointee, FieldTy>) -> Self {
        intrinsics::decode_protected_field_ptr::<FieldTy>(ptr.ptr) as Self
    }
}

#[repr(C)]
struct vector<T> {
    begin: CxxMutPtr<T, (PhantomData<vector_begin>, T)>,
    end: CxxMutPtr<T, (PhantomData<vector_end>, T)>,
}

impl<T> vector<T> {
    fn create(ptr1: *mut T, ptr2: *mut T) -> Self {
        Self { begin: ptr1.into(), end: ptr2.into() }
    }

    fn begin(&self) -> *mut T {
        self.begin.into()
    }

    fn end(&self) -> *mut T {
        self.end.into()
    }
}

fn main() {
    let vec: vector<i32> = vector::create(std::ptr::null_mut(), std::ptr::null_mut());
    println!("begin = {:?}", vec.begin());
    println!("end = {:?}", vec.end());
}
