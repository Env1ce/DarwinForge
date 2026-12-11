use crate::brakes::*;
use crate::population::{self, Population};

// wtf
#[unsafe(no_mangle)]
pub unsafe extern "C" fn population_init() -> *mut Population{

    let pop = Box::new(Population::new());
    return Box::into_raw(pop);

}
#[unsafe(no_mangle)]
pub unsafe fn destroy_population(popex : *mut Population) -> Result<() , PopulationError>{
    if popex.is_null(){
        return Err(PopulationError::NullPointer);
    }
    let pop = unsafe {Box::from_raw(popex)};

    drop(pop);
    Ok(())
}
#[unsafe(no_mangle)]
pub unsafe extern "C" fn population_destroy(ptr: *mut Population) -> i32 {
    let res =unsafe{ destroy_population(ptr)};
    match res{
        Ok(())=> 0,
        Err(PopulationError::NullPointer) => -1
    }
}