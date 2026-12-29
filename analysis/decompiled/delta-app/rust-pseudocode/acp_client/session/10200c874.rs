// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <acp_client::session::Sessions<acp_client::agent_connections::ForegroundWork>>::live
// Address: 0x10200c874; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMs0_NtCslNuI3ivjBNK_10acp_client7sessionINtB5_8SessionsNtNtB7_17agent_connections14ForegroundWorkE4liveCskBvt0J3yUNa_11acp_harness(mut a0: *mut u64, mut a1: *mut (), mut a2: *mut (), mut a3: u64)
{
  let mut v1: u8; // w8 | w9
  let mut v2: i64; // x28 | x8
  let mut v3: i64; // x20 | x24 | x8
  let mut v4: u64; // x19 | x2 | x8
  let mut v5: u64; // x8
  let mut v6: i32; // w0
  let mut v7: *mut (); // x0 | x22
  let mut v8: i64; // x28 | x8
  let mut v9: i64; // x22
  let mut v10: i64; // x23
  let mut v11: u64; // x23 | x8
  let mut v12: i64; // x24
  let mut v13: u64; // x25
  let mut v14: u64; // x25 | x26
  let mut v15: i64; // x27
  
  if *((a1 as i64 + 0x4b0) as *mut u8) & 1 != 0 {
    *a0 = 1;
    return;
  }
  if *((a1 as i64 + 0x40) as *mut i64) == -1 {
    *a0 = 0;
    return;
  }
  v9 = *((a1 as i64 + 0x498) as *mut i64);
  if v9 != 0 {
    v10 = *((a1 as i64 + 0x4a0) as *mut i64);
    loop {
      v14 = *((v9 + 0x42a) as *mut u16) as u64;
      v15 = v14 * 0x18;
      v13 = 0xffffffffffffffff;
      v8 = v9 + 8;
      v3 = v9 + 200;
      loop {
        v12 = v3;
        if v15 == 0 {
          /* kuna: unstructured goto to label_10200c940 */ panic!("kuna: unstructured goto to label_10200c940");
        }
        v2 = v8 + 0x18;
        v5 = *((v8 + 0x10) as *mut u64);
        v4 = a3;
        if v5 <= a3 {
          v4 = v5;
        }
        v6 = memcmp(a2,*((v8 + 8) as *mut *mut ()),v4);
        v3 = a3 - v5;
        if v6 != 0 {
          v3 = v6 as i64;
        }
        v1 = 0 < v3;
        if v3 <= -1 {
          v1 = 0xff;
        }
        v3 = v12 + 0x48;
        v13 += 1;
        v15 -= 0x18;
        v8 = v2;
        if !(v1 == 0x1) {
          break;
        }
      }
      v14 = v13;
      if v1 == b'\0' {
        if *((v12 + 0x88) as *mut u8) == 0x2 {
          *a0 = 0xffffffffffffffff;
          a0[1] = v3;
          return;
        }
        if 0 <= (a3 as i64) {
          /* kuna: unstructured goto to label_10200c9c0 */ panic!("kuna: unstructured goto to label_10200c9c0");
        }
        /* kuna: unstructured goto to label_10200c9b0 */ panic!("kuna: unstructured goto to label_10200c9b0");
      }
// label_10200c940:
      if v10 == 0 {
        break;
      }
      v9 = *((v9 + v14 * 8 + 0x430) as *mut i64);
      v10 -= 1;
    }
  }
  if 0 <= (a3 as i64) { // branch-flip
    if a3 != 0 { // branch-flip
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v11 = 1;
      v7 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(a3,1) as *mut ();
      if v7 == core::ptr::null_mut__ {
        /* kuna: unstructured goto to label_10200c9b4 */ panic!("kuna: unstructured goto to label_10200c9b4");
      }
      memcpy(v7,a2,a3);
    }
    else {
      v7 = 0x1 as *mut ();
    }
    v11 = 3;
  }
  else {
// label_10200c9b0:
    v11 = 0;
// label_10200c9b4:
    loop {
      __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(v11,a3);
// label_10200c9c0:
      if a3 == 0 {
        v7 = 0x1 as *mut ();
        /* kuna: unstructured goto to label_10200ca00 */ panic!("kuna: unstructured goto to label_10200ca00");
      }
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v11 = 1;
      v7 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(a3,1) as *mut ();
      if !(v7 == core::ptr::null_mut__) {
        break;
      }
    }
    memcpy(v7,a2,a3);
// label_10200ca00:
    v11 = 4;
  }
  *a0 = v11;
  a0[1] = a3;
  a0[2] = v7 as u64;
  a0[3] = a3;
  return;
}
