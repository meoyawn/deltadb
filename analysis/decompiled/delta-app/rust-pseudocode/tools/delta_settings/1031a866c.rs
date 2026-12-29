// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: tools::delta_settings::parse_setting_import
// Address: 0x1031a866c; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvNtCsjRfj4QlNGuc_5tools14delta_settings20parse_setting_import(mut a0: *mut struct_127, mut a1: *mut i64, mut a2: *mut i64, mut a3: *mut (), mut a4: u64, mut a5: u64, mut a6: u64) // return-dupe
{
  let mut v1: i64; // x22
  let mut v2: *mut (); // x23
  let mut v3: i64; // x24
  let mut v4: *mut i64; // stack - 0x90 | stack - 0xb8 | x25
  let mut v5: *mut i64; // stack - 0x88 | x19
  let mut v6: *mut i64; // stack - 0x88 | stack - 0x90 | stack - 0xb8 | x0 | x19 | x25 | x26
  let mut v7: [i64; 2]; // stack - 0xa8 | x8
  let mut v8: *mut (); // x0 | x2 | x23 | x24 | x25
  let mut v9: u8; // w8
  let mut v10: i64; // x20
  let mut v11: *mut i64; // stack - 0x78 | stack - 0x80 | x2 | x20 | x24 | x25 | x28
  let mut v12: u64; // x1 | x20 | x21
  let mut v13: *mut u64; // x21
  let mut v14: u64; // x24
  let mut v15: i64; // x26
  let mut v16: u64; // x27
  let mut v17: *mut i64; // stack - 0x80 | x28 | x8
  let mut v18: [u8; 16]; // x1:x0
  let mut v19: i64; // stack - 0x98 | x8
  let mut v20: *mut i64; // d0 | ram 0x106fed5e0 | stack - 0x78 | stack - 0x88 | x1 | x19 | x27
  let mut v21: *mut i64; // q0 | ram 0x106fed5e8 | stack - 0x80 | stack - 0x90 | stack - 0xb8 | x25 | x28
  let mut v22: *mut i64; // stack - 0x78 | stack - 0x88 | x1 | x27 | x8
  let mut v23: u64; // stack - 0x70
  let mut v24: u8; // stack - 0x68
  
  __RNvCsiugNVz9J4Up_9redaction12parse_dotenv(&mut v6,a5,a6);
  v11 = v22;
  v17 = v21;
  v5 = v20;
  v4 = v6;
  if a2 != 0xc as *mut i64 { // branch-flip
    if a3 != core::ptr::null_mut__ {
      /* kuna: unstructured goto to label_1031a8768 */ panic!("kuna: unstructured goto to label_1031a8768");
    }
    v21 = core::ptr::null_mut__;
    v24 = 1;
    v23 = 0x2f0000002f;
    v6 = a1;
    v20 = a2;
    v22 = a2;
    __RNvXs0_NtNtCs8Mbv00yxnRz_4core3str7patternNtB5_12CharSearcherNtB5_15ReverseSearcher15next_match_back(v7,&mut v6);
    if v7[0] == 1 {
      a4 = a2 as i64 - v19;
// label_1031a8870:
      v8 = (a1 as i64 + v19) as *mut ();
      if a4 != 0 {
        /* kuna: unstructured goto to label_1031a876c */ panic!("kuna: unstructured goto to label_1031a876c");
      }
    }
// label_1031a8874:
    v9 = 7;
// label_1031a887c:
    (*a0).field_0x8[0] = v9;
    (*a0).field_0x0 = 0xffffffffffffffff;
  }
  else {
    if *a1 == 0x7372656e6e75722f && *(&mut a1[1] as *mut i32) == 0x766e652f {
      v9 = 9;
      if ((a3 == core::ptr::null_mut__ && (v22 as u64 & 1 == 0)) && (v21 != core::ptr::null_mut__)) {
        v6 = v20;
        v22 = &mut v20[v21 as i64 * 6];
        v21 = v4;
        __RINvXs9_NtCsdUSM20XaA0S_8indexmap3mapINtB6_8IndexMapNtNtCshxvaOLs88l5_5alloc6string6StringNtNtCsiplOEWqr4uH_10serde_json5value5ValueEINtNtNtNtCs8Mbv00yxnRz_4core4iter6traits7collect12FromIteratorTBO_B1q_EE9from_iterINtNtNtB2e_8adapters3map3MapINtNtNtBS_3vec9into_iter8IntoIterTBO_BO_EENCNvNtCsjRfj4QlNGuc_5tools14delta_settings20parse_setting_import0EEB4F_(a0,&mut v6);
        return;
      }
      /* kuna: unstructured goto to label_1031a887c */ panic!("kuna: unstructured goto to label_1031a887c");
    }
    if a3 == core::ptr::null_mut__ {
      v20 = dat_106fed5e0;
      v21 = dat_106fed5e8;
      v22 = 0xc as *mut i64;
      v24 = 1;
      v23 = 0x2f0000002f;
      v6 = a1;
      __RNvXs0_NtNtCs8Mbv00yxnRz_4core3str7patternNtB5_12CharSearcherNtB5_15ReverseSearcher15next_match_back(v7,&mut v6);
      if v7[0] == 1 {
        a4 = 0xc - v19;
        /* kuna: unstructured goto to label_1031a8870 */ panic!("kuna: unstructured goto to label_1031a8870");
      }
      /* kuna: unstructured goto to label_1031a8874 */ panic!("kuna: unstructured goto to label_1031a8874");
    }
// label_1031a8768:
    v8 = a3;
    if a4 == 0 {
      /* kuna: unstructured goto to label_1031a8874 */ panic!("kuna: unstructured goto to label_1031a8874");
    }
// label_1031a876c:
    if v11 as u64 & 1 != 0 { // branch-flip
      v11 = v17;
      if a3 == core::ptr::null_mut__ {
        /* kuna: unstructured goto to label_1031a88b0 */ panic!("kuna: unstructured goto to label_1031a88b0");
      }
    }
    else {
      v11 = a3;
      if v17 != core::ptr::null_mut__ {
        v10 = 0;
        v16 = v17 as i64 * 0x30;
        loop {
          v17 = (v5 as i64 + v10) as *mut i64;
          v1 = *v17;
          v2 = v17[1] as *mut ();
          v3 = v17[3];
          v15 = v17[4];
          if (v17[2] != a4 || (memcmp(v2,v8,a4) != 0)) {
            if v1 != 0 {
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v2,v1,1);
            }
            if v3 != 0 {
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v15,v3,1);
            }
          }
          else if v1 != -1 {
            *((*a0).field_0x8 as *mut [u8; 16]) = *((v5 as i64 + v10 + 0x18) as *mut [u8; 16]);
            (*a0).field_0x18 = *((v5 as i64 + v10 + 0x28) as *mut u64);
            if v1 != 0 {
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v2,v1,1);
            }
            (*a0).field_0x0 = 0x8000000000000003;
            if v16 + -0x30 != v10 {
              v13 = (v5 as i64 + v10 + 0x50) as *mut u64;
              v12 = ((v16 - v10) - 0x30) as u64 / 0x30;
              loop {
                if v13[-4] != 0 {
                  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v13[-3],v13[-4],1);
                }
                if v13[-1] != 0 {
                  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*v13,v13[-1],1);
                }
                v13 = &mut v13[6];
                v12 -= 1;
                if !(v12 != 0) {
                  break;
                }
              }
            }
            /* kuna: unstructured goto to label_1031a8a3c */ panic!("kuna: unstructured goto to label_1031a8a3c");
          }
          v10 += 0x30;
          if !(v16 - v10 != 0) {
            break;
          }
        }
        (*a0).field_0x8[0] = 9;
        (*a0).field_0x0 = 0xffffffffffffffff;
        /* kuna: unstructured goto to label_1031a8a3c */ panic!("kuna: unstructured goto to label_1031a8a3c");
      }
// label_1031a88b0:
      if v11 == core::ptr::null_mut__ {
        v18 = __RINvMNtCs8Mbv00yxnRz_4core3stre12trim_matchesNvMNtNtB5_4char7methodsc13is_whitespaceECsjRfj4QlNGuc_5tools(a5,a6);
        v12 = SUB168(v18,8);
        if v12 != 0 {
          if 0 <= (v12 as i64) { // branch-flip
            __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
            v14 = 1;
            v8 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v12,1) as *mut ();
            if v8 != core::ptr::null_mut__ {
              memcpy(v8,SUB168(v18,0),v12);
              (*a0).field_0x0 = 0x8000000000000003;
              *((*a0).field_0x8 as *mut u64) = v12;
              (*a0).field_0x10 = v8;
              (*a0).field_0x18 = v12;
              /* kuna: unstructured goto to label_1031a8a3c */ panic!("kuna: unstructured goto to label_1031a8a3c");
            }
          }
          else {
            v14 = 0;
          }
          __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(v14,v12);
        }
      }
    }
    (*a0).field_0x8[0] = 9;
    (*a0).field_0x0 = 0xffffffffffffffff;
  }
  if v17 != core::ptr::null_mut__ {
    v11 = &mut v5[4];
    loop {
      if v11[-4] != 0 {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v11[-3],v11[-4],1);
      }
      if v11[-1] != 0 {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*v11,v11[-1],1);
      }
      v11 = &mut v11[6];
      v17 = (v17 as i64 + -1) as *mut ();
      if !(v17 != core::ptr::null_mut__) {
        break;
      }
    }
  }
// label_1031a8a3c:
  if v4 != core::ptr::null_mut__ {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v5,v4 as i64 * 0x30,8); // tail-call
    return;
  }
  return;
}
