// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <deltadb::subscription::EditSubscription>::peek
// Address: 0x10605829c; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMs_NtCs3D23YHuNlAj_7deltadb12subscriptionNtB4_16EditSubscription4peek(mut a0: *mut u64, mut a1: *mut i64)
{
  let mut v1: *mut u64; // x0 | x12
  let mut v2: *mut u64; // x8
  let mut v3: *mut u64; // x14 | x23 | x9
  let mut v4: u64; // x10 | x22
  let mut v5: *mut u64; // x11 | x14 | x23 | x9
  let mut v6: *mut u64; // x0 | x12 | x9
  let mut v7: *mut u64; // x12
  let mut v8: u64; // x11 | x13
  let mut v9: u64; // x10 | x11 | x13 | x19 | x22 | x9
  let mut v10: u64; // d0 | q0 | x20
  let mut v11: i64; // x21
  let mut v12: u64; // x10 | x22
  let mut v13: *mut u64; // x14 | x23 | x9
  let mut v14: u64; // d1 | q0
  let mut v15: u64; // d1 | q1
  let mut v16: u64; // q1
  let mut v17: u64; // q2
  let mut v18: u64; // d3
  let mut v19: u64; // q3
  
  v11 = *a1;
  if 0x7fffffffffffffff <= *((v11 + 0x10) as *mut u64) {
    __RNvNtCs8Mbv00yxnRz_4core4cell30panic_already_mutably_borrowed(0x1099426c0); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
  }
  *((v11 + 0x10) as *mut u64) = *((v11 + 0x10) as *mut u64) + 1;
  v12 = *((v11 + 0x28) as *mut u64);
  v9 = v12 * 0x20;
  if v12 >> 0x3b == 0 && v9 < 0x7ffffffffffffff9 {
    /* kuna: unstructured goto to label_1060582f8 */ panic!("kuna: unstructured goto to label_1060582f8");
  }
  v10 = 0;
  loop {
    __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(v10,v9);
    a0 = v2;
// label_1060582f8:
    if v9 == 0 {
      v1 = 0x8 as *mut u64;
      /* kuna: unstructured goto to label_1060583ac */ panic!("kuna: unstructured goto to label_1060583ac");
    }
    v13 = *((v11 + 0x20) as *mut *mut u64);
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v10 = 8;
    v1 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v9,8) as *mut u64;
    if !(v1 == core::ptr::null_mut__) {
      break;
    }
  }
  if v12 != 0 {
    v9 = v12;
    if v12 - 1 <= v12 {
      v9 = v12 - 1;
    }
    if 2 <= v9 { // branch-flip
      v9 &= 0x7fffffffffffffe;
      v3 = &mut v13[v9 * 4];
      v4 = v12 - v9;
      v6 = v1;
      v8 = v9;
      v5 = v13;
      loop {
        v10 = *v5;
        v14 = v5[1];
        v15 = v5[2];
        v16 = v5[3];
        v17 = v5[5];
        v18 = v5[6];
        v19 = v5[7];
        v6[4] = v5[4];
        v6[5] = v17;
        v6[6] = v18;
        v6[7] = v19;
        v7 = &mut v6[8];
        *v6 = v10;
        v6[1] = v14;
        v6[2] = v15;
        v6[3] = v16;
        v5 = &mut v5[8];
        v8 -= 2;
        v6 = v7;
        if !(v8 != 0) {
          break;
        }
      }
    }
    else {
      v9 = 0;
      v3 = v13;
      v4 = v12;
    }
    v5 = &mut v1[v9 * 4 + 2];
    loop {
      if v3 == &mut v13[v12 * 4] {
        break;
      }
      v6 = &mut v3[4];
      v10 = v3[1];
      v14 = v3[2];
      v15 = v3[3];
      v5[-2] = *v3;
      v5[-1] = v10;
      *v5 = v14;
      v5[1] = v15;
      v5 = &mut v5[4];
      v4 -= 1;
      v3 = v6;
      if !(v4 != 0) {
        break;
      }
    }
  }
// label_1060583ac:
  *a0 = v12;
  a0[1] = v1 as u64;
  a0[2] = v12;
  *((v11 + 0x10) as *mut i64) = *((v11 + 0x10) as *mut i64) + -1;
  return;
}
