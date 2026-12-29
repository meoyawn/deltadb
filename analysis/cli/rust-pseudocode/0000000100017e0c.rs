// Kuna 1.906 unsafe Rust pseudocode reconstructed from this binary.
// This is neither original source nor necessarily valid/complete Rust.
// Address: 0x0000000100017e0c; symbol: delta::current_thread_id

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvCs40CL2fjZNU_5delta17current_thread_id(mut a0: *mut i64)
{
  let mut v1: [u32; 2]; // stack - 0x40 | w8
  let mut v2: i64; // d0 | stack - 0x38 | x1
  let mut v3: i64; // q0 | stack - 0x30
  let mut v4: i64; // stack - 0x28 | x8
  
  __RNvNvNtCs82bWklYMk3w_3std3env3var5inner(v1,_DELTA_CURRENT_THREAD_IDcould_not_find_this_command_s_parent_process__pass___owner_pidunexpected_resultcredential_input_must_include_a_nonempty_access_tokenresult_limit_must_be_greater_than_0Signed_out__Saved_credentials_were_deleted__n_,0x17);
  if v1[0] & 1 == 0 {
    *a0 = v2;
    a0[1] = v3;
    a0[2] = v4;
    return;
  }
  *a0 = -1;
  if v2 == -1 || v2 == 0 {
    return;
  }
  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v3,v2,1); // tail-call
  return;
}
