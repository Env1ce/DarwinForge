use crate::brakes::*;
use crate::population::{self, Population};

// wtf
#[unsafe(no_mangle)]
pub unsafe extern "C" fn population_init() -> *mut Population{

    let pop = Box::new(Population::new());
    return Box::into_raw(pop);

}
#[unsafe(no_mangle)]
pub unsafe fn destroy_population(popex : *mut Population) -> Result<() , DarwinError>{
    if popex.is_null(){
        return Err(DarwinError::NullPointer);
    }
    let pop = unsafe {Box::from_raw(popex)};

    drop(pop);
    Ok(())
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn population_destroy(ptr: *mut Population) -> i32 {
    let res =unsafe{ destroy_population(ptr)};
    handle_result(res, |_|())

}