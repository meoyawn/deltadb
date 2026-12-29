// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: delta_common::message_preview::message_preview
// Address: 0x103a068d8; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvNtCs5yj3heXl1W2_12delta_common15message_preview15message_preview(mut a0: *mut u64, mut a1: u64, mut a2: u64, mut a3: u64, mut a4: u64, mut a5: u64) // return-dupe x2
{
  let mut v1: *mut u8; // x22 | x8
  let mut v2: *mut u8; // x19
  let mut v3: u32; // w28 | w9
  let mut v4: u64; // x8
  let mut v5: u64; // x2 | x8
  let mut v6: u32; // w9
  let mut v7: u8; // tmp
  let mut v8: u64; // x8
  let mut v9: u8; // w9
  let mut v10: [u8; 440]; // stack - 0x3d8
  let mut v11: [u8; 448]; // stack - 0x220
  let mut v12: i64; // stack - 0x3f0 | x1 | x8
  let mut v13: *mut (); // x0 | x22
  let mut v14: *mut (); // x0 | x24
  let mut v15: i64; // stack - 0x3e8 | x1 | x20 | x24
  let mut v16: u8; // w19
  let mut v17: *mut u8; // x0 | x22 | x8
  let mut v18: i64; // stack - 0x3e0 | x23
  let mut v19: u64; // x23
  let mut v20: i64; // stack - 0x3e8 | x20 | x24
  let mut v21: u64; // x25
  let mut v22: u64; // x1 | x21 | x27
  let mut v23: [u8; 16]; // x1:x0
  let mut v24: i64; // stack - 0x3e8 | x20 | x24
  let mut v25: i64; // stack - 0x3e0 | x23
  
  v12 = 0;
  v24 = 1;
  v25 = 0;
  __RNvMsB_NtCs3D23YHuNlAj_7deltadb6clientNtB5_14BufferSnapshot15chunks_in_range(v10);
  memcpy(v11,v10,0x1b8);
  v23 = __RNvXsc_NtCs3D23YHuNlAj_7deltadb4ropeINtB5_15RopeSliceChunksNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorENtNtNtNtCs8Mbv00yxnRz_4core4iter6traits8iterator8Iterator4nextCs5yj3heXl1W2_12delta_common(v11);
  v15 = SUB168(v23,8);
  v17 = SUB168(v23,0);
  if v17 == core::ptr::null_mut__ {
    /* kuna: unstructured goto to label_103a06cfc */ panic!("kuna: unstructured goto to label_103a06cfc");
  }
  v18 = 0;
  v22 = 0;
  v21 = 0;
  v20 = 1;
  loop {
    v2 = &mut v17[v15];
    while v17 != v2 {
      v3 = *v17 as u32;
      v1 = &mut v17[1]; // branch-flip
      if b'\0' <= (*v17 as u8) {
// label_103a069a8:
        v17 = v1;
        if v3 != 10 {
          /* kuna: unstructured goto to label_103a06b6c */ panic!("kuna: unstructured goto to label_103a06b6c");
        }
// label_103a06a54:
        if SUB168(__RINvMNtCs8Mbv00yxnRz_4core3stre12trim_matchesNvMNtNtB5_4char7methodsc13is_whitespaceECs5yj3heXl1W2_12delta_common(v20,v18),8) == 0 {
          loop {
            v25 = 0;
            if v17 == v2 {
              v18 = 0;
              v22 = 0;
              /* kuna: unstructured goto to label_103a06c98 */ panic!("kuna: unstructured goto to label_103a06c98");
            }
            v3 = *v17 as u32;
            v1 = &mut v17[1];
            if (*v17 as u8) <= 0xff {
              if 0xe0 <= v3 { // branch-flip
                v6 = v17[2] & 0x3f | (v17[1] & 0x3f) << 6;
                if 0xf0 <= v3 { // branch-flip
                  v3 = v17[3] & 0x3f | v6 << 6 | (v3 & 7) << 0x12;
                  v1 = &mut v17[4];
                }
                else {
                  v3 = v6 | (v3 & 0x1f) << 0xc;
                  v1 = &mut v17[3];
                }
              }
              else {
                v3 = v17[1] & 0x3f | (v3 & 0x1f) << 6;
                v1 = &mut v17[2];
              }
            }
            v17 = v1;
            if v3 != 10 {
              v18 = 0;
              v22 = 0;
              /* kuna: unstructured goto to label_103a06b6c */ panic!("kuna: unstructured goto to label_103a06b6c");
            }
            if !(SUB168(__RINvMNtCs8Mbv00yxnRz_4core3stre12trim_matchesNvMNtNtB5_4char7methodsc13is_whitespaceECs5yj3heXl1W2_12delta_common(v20,0),8) == 0) {
              break;
            }
          }
          v18 = 0;
          v22 = 0;
        }
        if a4 <= v21 + 1 {
          /* kuna: unstructured goto to label_103a06ca8 */ panic!("kuna: unstructured goto to label_103a06ca8");
        }
        v21 += 1;
        if v12 == v18 {
          __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs5yj3heXl1W2_12delta_common(&mut v12,v18,1,1,1);
        }
        *((v24 + v18) as *mut u8) = 10;
        v18 += 1;
        v20 = v24;
        v15 = v24;
      }
      else {
        v1 = &mut v17[1];
        if 0xe0 <= v3 { // branch-flip
          v6 = v17[2] & 0x3f | (*v1 & 0x3f) << 6;
          if 0xf0 <= v3 {
            v3 = v17[3] & 0x3f | v6 << 6 | (v3 & 7) << 0x12;
            v1 = &mut v17[4];
            /* kuna: unstructured goto to label_103a069a8 */ panic!("kuna: unstructured goto to label_103a069a8");
          }
          v17 = &mut v17[3];
          v3 = v6 | (v3 & 0x1f) << 0xc;
        }
        else {
          v17 = &mut v17[2];
          v3 = *v1 & 0x3f | (v3 & 0x1f) << 6;
        }
        if v3 == 10 {
          /* kuna: unstructured goto to label_103a06a54 */ panic!("kuna: unstructured goto to label_103a06a54");
        }
// label_103a06b6c:
        if 0x80 <= v3 { // branch-flip
          v4 = 3;
          if 0x10000 <= v3 {
            v4 = 4;
          }
          v5 = 2;
          if 0x800 <= v3 {
            v5 = v4;
          }
          v15 = v24;
          if ((v12 - v18) as u64) < v5 {
            __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs5yj3heXl1W2_12delta_common(&mut v12,v18,v5,1,1);
            v20 = v24;
            v15 = v24;
          }
          v9 = v3 as u8 & 0x3f | 0x80;
          v8 = v20 + v18;
          if 0x800 <= v3 { // branch-flip
            v7 = (v3 >> 6) as u8 & 0x3f | 0x80;
            if v3 >> 0x10 != 0 { // branch-flip
              *(v8 as *mut u8) = (v3 >> 0x12) as u8 | 0xf0;
              *((v8 + 1) as *mut u8) = (v3 >> 0xc) as u8 & 0x3f | 0x80;
              *((v8 + 2) as *mut u8) = v7;
              *((v8 + 3) as *mut u8) = v9;
              v18 += 4;
            }
            else {
              *(v8 as *mut u8) = (v3 >> 0xc) as u8 | 0xe0;
              *((v8 + 1) as *mut u8) = v7;
              *((v8 + 2) as *mut u8) = v9;
              v18 += 3;
            }
          }
          else {
            *(v8 as *mut u8) = (v3 >> 6) as u8 | 0xc0;
            *((v8 + 1) as *mut u8) = v9;
            v18 += 2;
          }
        }
        else {
          if v12 == v18 {
            __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs5yj3heXl1W2_12delta_common(&mut v12,v18,1,1,1);
          }
          *((v24 + v18) as *mut u8) = v3 as u8;
          v18 += 1;
          v20 = v24;
          v15 = v24;
        }
      }
      v22 += 1;
      v24 = v15;
      v25 = v18;
      if a5 <= v22 {
        v16 = 1;
        v23 = __RINvMNtCs8Mbv00yxnRz_4core3stre12trim_matchesNvMNtNtB5_4char7methodsc13is_whitespaceECs5yj3heXl1W2_12delta_common(v15,v18);
        v22 = SUB168(v23,8);
        v13 = SUB168(v23,0);
        /* kuna: unstructured goto to label_103a06cc0 */ panic!("kuna: unstructured goto to label_103a06cc0");
      }
    }
// label_103a06c98:
    v23 = __RNvXsc_NtCs3D23YHuNlAj_7deltadb4ropeINtB5_15RopeSliceChunksNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorENtNtNtNtCs8Mbv00yxnRz_4core4iter6traits8iterator8Iterator4nextCs5yj3heXl1W2_12delta_common(v11);
    v15 = SUB168(v23,8);
    v17 = SUB168(v23,0);
    if !(v17 != core::ptr::null_mut__) {
      break;
    }
  }
// label_103a06ca8:
  v15 = v24;
  v16 = 0;
  v23 = __RINvMNtCs8Mbv00yxnRz_4core3stre12trim_matchesNvMNtNtB5_4char7methodsc13is_whitespaceECs5yj3heXl1W2_12delta_common(v24,v18);
  v22 = SUB168(v23,8);
  v13 = SUB168(v23,0);
// label_103a06cc0:
  loop {
    if v22 == 0 {
      *a0 = 0xffffffffffffffff;
      if v12 == 0 {
        return;
      }
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v15,v12,1); // return-dupe
      return;
    }
    if 0 <= (v22 as i64) { // branch-flip
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v19 = 1;
      v14 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v22,1) as *mut ();
      if v14 != core::ptr::null_mut__ {
        memcpy(v14,v13,v22);
        *a0 = v22;
        a0[1] = v14 as u64;
        a0[2] = v22;
        *(&mut a0[3] as *mut u8) = v16;
        if v12 == 0 {
          return;
        }
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v15,v12,1);
        return;
      }
    }
    else {
      v19 = 0;
    }
    __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(v19,v22);
// label_103a06cfc:
    v15 = v24;
    v16 = 0;
    v23 = __RINvMNtCs8Mbv00yxnRz_4core3stre12trim_matchesNvMNtNtB5_4char7methodsc13is_whitespaceECs5yj3heXl1W2_12delta_common(v24,0);
    v22 = SUB168(v23,8);
    v13 = SUB168(v23,0);
  }
}
