// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <delta_runner::mcp::McpToolCache>::new
// Address: 0x1022b91c0; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMs2_NtCs9gzNNEMJy83_12delta_runner3mcpNtB5_12McpToolCache3new(mut a0: *mut u64, mut a1: u64, mut a2: u64)
{
  let mut v1: [u8; 16]; // q2 | ram 0x10961d150
  let mut v2: *mut u64; // x0 | x22
  let mut v3: *mut [u8; 16]; // x0
  let mut v4: *mut u64; // x0
  let mut v5: [u8; 16]; // q0
  
  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
  v2 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x48,8) as *mut u64;
  if v2 != core::ptr::null_mut__ { // branch-flip
    v3 = __RNvYNCNKNvNvMNtNtCs82bWklYMk3w_3std4hash6randomNtBb_11RandomState3new4KEYS0s_0INtNtNtCs8Mbv00yxnRz_4core3ops8function6FnOnceTINtNtB1l_6option6OptionQIB20_INtNtB1l_4cell4CellTyyEEEEEE9call_onceCs9gzNNEMJy83_12delta_runner(0) as *mut [u8; 16];
    if v3 == core::ptr::null_mut__ {
      __RNvNtNtCs82bWklYMk3w_3std6thread5local18panic_access_error(0x10961e3e8); // return-dupe, warn: funcboundflow: fall-through reached the next function entry; truncating flow here
    }
    v5 = *v3;
    *(*v3 as *mut i64) = *(*v3 as *mut i64) + 1;
    *v2 = 1;
    v2[1] = 1;
    v2[2] = 0;
    v1 = dat_10961d150;
    *(&mut v2[3] as *mut [u8; 16]) = dat_10961d140;
    *(&mut v2[5] as *mut [u8; 16]) = v1;
    *(&mut v2[7] as *mut [u8; 16]) = v5;
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v4 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x18,8) as *mut u64;
    if v4 != core::ptr::null_mut__ {
      *v4 = 1;
      v4[1] = 1;
      v4[2] = 0;
      *a0 = a1;
      a0[1] = a2;
      a0[2] = v2 as u64;
      a0[3] = v4 as u64;
      return;
    }
  }
  else {
    __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x48);
  }
  __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x18);
  __RNvNtNtCs82bWklYMk3w_3std6thread5local18panic_access_error(0x10961e3e8);
}
