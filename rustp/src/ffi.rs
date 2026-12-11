use core::slice;

#[unsafe(no_mangle)]
pub unsafe extern "C" fn df_test (data : *const f64 , len : usize , output : *mut f64 , outlen : usize){
    let slice = unsafe {
        std::slice::from_raw_parts(data, len)
    };
    let res = unsafe {
        std::slice::from_raw_parts_mut(output, outlen)
    };
    for i in 0..len{
        res[i] = slice[i]*2.0;
    }
    0;
}   