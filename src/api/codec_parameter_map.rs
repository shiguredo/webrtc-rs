use crate::const_non_null::ConstNonNull;
use crate::helper::non_null::{expect_non_null, expect_non_null_const};
use crate::{CxxString, CxxStringRef, ffi};
use std::marker::PhantomData;
use std::ptr::NonNull;

/// `webrtc::CodecParameterMap` の読み取り専用の借用ラッパー。
#[derive(Clone, Copy)]
pub struct CodecParameterMapRef<'a> {
    raw: ConstNonNull<ffi::webrtc_CodecParameterMap>,
    _marker: PhantomData<&'a ffi::webrtc_CodecParameterMap>,
}

unsafe impl<'a> Send for CodecParameterMapRef<'a> {}

impl<'a> CodecParameterMapRef<'a> {
    /// C 側のポインタから生成する。
    pub(crate) fn from_raw(raw: ConstNonNull<ffi::webrtc_CodecParameterMap>) -> Self {
        Self {
            raw,
            _marker: PhantomData,
        }
    }

    /// FFI に渡す生ポインタ。
    pub(crate) fn as_ptr(&self) -> *const ffi::webrtc_CodecParameterMap {
        self.raw.as_ptr()
    }

    /// 要素数を取得する。
    pub fn len(&self) -> usize {
        let len = unsafe { ffi::webrtc_CodecParameterMap_size(self.raw.as_ptr()) };
        len.max(0) as usize
    }

    /// 空かどうかを返す。
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// キーに対応する値を返す。キーが存在しない場合は `None` を返す。
    ///
    /// 返した参照は、借用元のマップに要素を追加・削除するまで有効。
    pub fn get(&self, key: &str) -> Option<CxxStringRef<'_>> {
        let contains = unsafe {
            ffi::webrtc_CodecParameterMap_contains(
                self.raw.as_ptr(),
                key.as_ptr() as *const _,
                key.len(),
            )
        };
        if contains == 0 {
            return None;
        }
        // キーの存在を確認済みなので、存在しないキーで停止する at() を呼んでよい。
        let value = unsafe {
            ffi::webrtc_CodecParameterMap_at_const(
                self.raw.as_ptr(),
                key.as_ptr() as *const _,
                key.len(),
            )
        };
        Some(CxxStringRef::from_ptr(expect_non_null_const(
            value,
            "webrtc_CodecParameterMap_at_const",
        )))
    }

    /// キーと値の組をキーの昇順で返すイテレータを生成する。
    ///
    /// イテレータが生存している間は、借用元のマップを変更してはならない。
    pub fn iter(&self) -> CodecParameterMapIter<'_> {
        let iter = unsafe { ffi::webrtc_CodecParameterMap_iter_new(self.raw.as_ptr()) };
        let raw_iter = expect_non_null(iter, "webrtc_CodecParameterMap_iter_new");
        CodecParameterMapIter {
            raw: raw_iter,
            _marker: PhantomData,
        }
    }
}

/// `webrtc::CodecParameterMap` の可変借用ラッパー。
pub struct CodecParameterMapRefMut<'a> {
    raw: NonNull<ffi::webrtc_CodecParameterMap>,
    _marker: PhantomData<&'a mut ffi::webrtc_CodecParameterMap>,
    cref: CodecParameterMapRef<'a>,
}

unsafe impl<'a> Send for CodecParameterMapRefMut<'a> {}

impl<'a> CodecParameterMapRefMut<'a> {
    /// C 側のポインタから生成する。
    pub(crate) fn from_raw(raw: NonNull<ffi::webrtc_CodecParameterMap>) -> Self {
        Self {
            raw,
            _marker: PhantomData,
            cref: CodecParameterMapRef::from_raw(ConstNonNull::from(raw)),
        }
    }

    /// FFI に渡す生ポインタ。
    pub(crate) fn as_mut_ptr(&self) -> *mut ffi::webrtc_CodecParameterMap {
        self.raw.as_ptr()
    }

    /// キーと値を設定する。
    ///
    /// キーが無ければ追加し、既にあれば値を上書きする。
    /// null バイトを含んでいてもエラーにしない。
    pub fn set(&mut self, key: &str, value: &str) {
        unsafe {
            ffi::webrtc_CodecParameterMap_set(
                self.as_mut_ptr(),
                key.as_ptr() as *const _,
                key.len(),
                value.as_ptr() as *const _,
                value.len(),
            );
        }
    }

    /// 読み取り専用の借用ラッパーを返す。
    pub fn as_ref(&self) -> CodecParameterMapRef<'_> {
        self.cref
    }

    /// 要素数を取得する。
    pub fn len(&self) -> usize {
        self.cref.len()
    }

    /// 空かどうかを返す。
    pub fn is_empty(&self) -> bool {
        self.cref.is_empty()
    }

    /// キーに対応する値を返す。キーが存在しない場合は `None` を返す。
    ///
    /// 返した参照は、借用元のマップに要素を追加・削除するまで有効。
    pub fn get(&self, key: &str) -> Option<CxxStringRef<'_>> {
        self.cref.get(key)
    }

    /// キーと値の組をキーの昇順で返すイテレータを生成する。
    ///
    /// イテレータが生存している間は、借用元のマップを変更してはならない。
    pub fn iter(&self) -> CodecParameterMapIter<'_> {
        self.cref.iter()
    }
}

/// `CodecParameterMapRef` のイテレータ。
pub struct CodecParameterMapIter<'a> {
    raw: NonNull<ffi::webrtc_CodecParameterMap_iter>,
    _marker: PhantomData<&'a ffi::webrtc_CodecParameterMap>,
}

unsafe impl<'a> Send for CodecParameterMapIter<'a> {}

impl<'a> Iterator for CodecParameterMapIter<'a> {
    type Item = (String, String);

    fn next(&mut self) -> Option<Self::Item> {
        let mut key = std::ptr::null_mut();
        let mut value = std::ptr::null_mut();
        let has_next = unsafe {
            ffi::webrtc_CodecParameterMap_iter_next(self.raw.as_ptr(), &mut key, &mut value)
        };
        if has_next == 0 {
            return None;
        }
        // key, value が null になることは無いはず
        let key = CxxString::from_unique(expect_non_null(key, "key"));
        let value = CxxString::from_unique(expect_non_null(value, "value"));
        // key, value が UTF-8 に変換できないことはあるはずなので、ちゃんと処理する
        Some((key.to_string().ok()?, value.to_string().ok()?))
    }
}

impl<'a> Drop for CodecParameterMapIter<'a> {
    fn drop(&mut self) {
        unsafe { ffi::webrtc_CodecParameterMap_iter_delete(self.raw.as_ptr()) };
    }
}
