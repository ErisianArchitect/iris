#![allow(unsafe_op_in_unsafe_fn)]


use ::std::{
    ops::{Range},
};

#[must_use]
#[inline]
pub const unsafe fn subslice_unchecked<T>(slice: &[T], range: Range<usize>) -> &[T] {
    let ptr = slice.as_ptr();
    let start_ptr = ptr.add(range.start);
    let len = range.end - range.start;
    ::core::slice::from_raw_parts(start_ptr, len)
}

#[must_use]
#[inline]
pub const unsafe fn subslice_mut_unchecked<T>(slice: &mut [T], range: Range<usize>) -> &mut [T] {
    let ptr = slice.as_mut_ptr();
    let start_ptr = ptr.add(range.start);
    let len = range.end - range.start;
    ::core::slice::from_raw_parts_mut(start_ptr, len)
}

#[must_use]
#[inline]
pub const fn subslice<T>(slice: &[T], range: Range<usize>) -> &[T] {
    if range.end < range.start {
        panic!("Invalid range.");
    }
    if range.end > slice.len() {
        panic!("Range out of bounds.");
    }
    unsafe { subslice_unchecked(slice, range) }
}

#[must_use]
#[inline]
pub const fn subslice_mut<T>(slice: &mut [T], range: Range<usize>) -> &mut [T] {
    if range.end < range.start {
        panic!("Invalid range.");
    }
    if range.end > slice.len() {
        panic!("Range out of bounds.");
    }
    unsafe { subslice_mut_unchecked(slice, range) }
}

#[must_use]
#[inline]
pub const unsafe fn substr_unchecked(s: &str, range: Range<usize>) -> &str {
    let byte_slice = subslice_unchecked(s.as_bytes(), range);
    str::from_utf8_unchecked(byte_slice)
}

#[must_use]
#[inline]
pub const fn substr(s: &str, range: Range<usize>) -> &str {
    if range.end < range.start {
        panic!("Invalid range.");
    }
    if range.end > s.len() {
        panic!("Range out of bounds.");
    }
    if !s.is_char_boundary(range.start)
    || !s.is_char_boundary(range.end) {
        panic!("Range not on char boundaries.");
    }
    unsafe { substr_unchecked(s, range) }
}
