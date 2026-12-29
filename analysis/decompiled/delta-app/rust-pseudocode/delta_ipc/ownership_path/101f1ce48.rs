// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: delta_ipc::ownership_path
// Address: 0x101f1ce48; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvCslVgUnQAawMN_9delta_ipc14ownership_path(mut a0: *mut u64, mut a1: *mut (), mut a2: u64)
{
  let mut v1: u64; // d0 | stack - 0x48 | stack - 0x58 | x1 | x20
  let mut v2: *mut (); // stack - 0x50 | x0 | x22
  let mut v3: u64; // x23
  let mut v4: *mut (); // q0 | stack - 0x50 | x0 | x22 | x9
  let mut v5: u64; // stack - 0x48 | stack - 0x58 | x1 | x20 | x8
  
  if 0 <= (a2 as i64) {
    if a2 != 0 { // branch-flip
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v3 = 1;
      v2 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(a2,1) as *mut ();
      if v2 == core::ptr::null_mut__ {
        __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(v3,a2); // return-dupe, warn: funcboundflow: fall-through reached the next function entry; truncating flow here
      }
      memcpy(v2,a1,a2);
    }
    else {
      v2 = 0x1 as *mut ();
    }
    v1 = a2;
    v4 = v2;
    v5 = a2;
    __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECslVgUnQAawMN_9delta_ipc(&mut v1,a2);
    *((v4 as i64 + v5) as *mut u32) = 0x636f6c2e;
    *(&mut ((v4 as i64 + v5) as *mut u32)[1] as *mut u8) = 0x6b;
    *a0 = v1;
    a0[1] = v4 as u64;
    a0[2] = v5 + 5;
    return;
  }
  v3 = 0;
  __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(v3,a2);
}
