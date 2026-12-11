use core::error;

use pyo3::types::code;
use serde::de::value;

#[repr(i32)]
pub (crate) enum DarwinError{
    NullPointer = -1

}
impl DarwinError {
    pub(crate) fn code(self) -> i32{-1}
}

pub(crate) fn handle_result <T>(result : Result<T , DarwinError> , on_success : impl FnOnce(T)) -> i32{
    match result{
        Ok(value) => {on_success(value); 0},
        Err(error) => error.code(),
    }

        
    
}
pub(crate) trait ErrorCode {
    fn code (&self) -> i32;

    fn message (&self) -> &'static str;
}
