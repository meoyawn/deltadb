// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <delta_runner::runner_auth::RunnerTokenProvider>::new
// Address: 0x10239cd74; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMs0_NtCs9gzNNEMJy83_12delta_runner11runner_authNtB5_19RunnerTokenProvider3new(mut a0: *mut u64, mut a1: u64, mut a2: *mut u64)
{
  let mut v1: *mut [u8; 16]; // x0 | x22
  let mut v2: *mut [u8; 16]; // x0 | x23
  let mut v3: *mut struct_57; // x0
  let mut v4: [u8; 16]; // d0 | q0
  let mut v5: [u8; 16]; // d0 | q0
  let mut v6: u64; // q0
  let mut v7: u64; // d1
  let mut v8: u64; // q1
  
  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
  v1 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x40,8) as *mut [u8; 16];
  if v1 != core::ptr::null_mut__ { // branch-flip
    v4._8_8_ = 1;
    v4._0_8_ = 1;
    *v1 = v4._0_16_;
    v1[1] = dat_106fe71c0;
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v2 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x50,8) as *mut [u8; 16];
    if v2 != core::ptr::null_mut__ {
      v5._8_8_ = 1;
      v5._0_8_ = 1;
      *v2 = v5._0_16_;
      *(v2[1] as *mut u64) = 0;
      *(&mut v2[1][8] as *mut u64) = 0;
      v2[2][0] = 0;
      *(&mut v2[2][8] as *mut u64) = 0;
      *(v2[3] as *mut u64) = 8;
      *(v2[4] as *mut u64) = 0;
      *(&mut v2[4][8] as *mut u64) = 0;
      *(&mut v2[3][8] as *mut u64) = 0;
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v3 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x18,8) as *mut struct_57;
      if v3 != core::ptr::null_mut__ {
        (*v3).field_0x0 = 1;
        (*v3).field_0x8 = 1;
        (*v3).field_0x10 = 0;
        v6 = a2[1];
        v7 = a2[2];
        v8 = a2[3];
        *a0 = *a2;
        a0[1] = v6;
        a0[2] = v7;
        a0[3] = v8;
        v6 = a2[5];
        v7 = a2[6];
        v8 = a2[7];
        a0[4] = a2[4];
        a0[5] = v6;
        a0[6] = v7;
        a0[7] = v8;
        a0[8] = a1;
        a0[9] = v1 as u64;
        a0[10] = v2 as u64;
        a0[0xb] = v3 as u64;
        return;
      }
      __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x18); // return-dupe, warn: funcboundflow: fall-through reached the next function entry; truncating flow here
    }
  }
  else {
    __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x40);
  }
  __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x50);
  __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x18);
}
