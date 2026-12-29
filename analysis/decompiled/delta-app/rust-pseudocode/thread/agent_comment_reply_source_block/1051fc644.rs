// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: thread::agent_comment_reply_source_block
// Address: 0x1051fc644; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvCsd3o7nXBhynO_6thread32agent_comment_reply_source_block(mut a0: *mut struct_98, mut a1: u64, mut a2: u64, mut a3: u64, mut a4: i64, mut a5: u64) // return-dupe x7
{
  let mut v1: u64; // stack - 0x3300 | x25
  let mut v2: u32; // stack - 0x32f8 | w8
  let mut v3: u32; // stack - 0x3310 | w8
  let mut v4: i64; // stack - 0x3348 | x25
  let mut v5: u64; // d0 | stack - 0x33d0
  let mut v6: [u8; 16]; // q1 | stack - 0x32e0 | stack - 0x90
  let mut v7: [i64; 64]; // stack - 0x3260
  let mut v8: [u64; 499]; // stack - 0x2ff8
  let mut v9: i32; // w0
  let mut v10: u64; // stack - 0x3300 | x0 | x1 | x23 | x25
  let mut v11: u64; // x0 | x24
  let mut v12: u64; // x1 | x10 | x23
  let mut v13: i64; // x19 | x26 | x9
  let mut v14: [u8; 16]; // x1:x0
  let mut v15: u64; // q0 | stack - 0x33c8
  let mut v16: u64; // d1 | stack - 0x33c0
  let mut v17: u64; // q1 | stack - 0x33b8
  let mut v18: u64; // d2 | stack - 0x33b0
  let mut v19: u64; // q2 | stack - 0x33a8
  let mut v20: u64; // d3 | stack - 0x33a0
  let mut v21: u64; // q3 | stack - 0x3398
  let mut v22: [u8; 16]; // q0 | stack - 0x3390
  let mut v23: u64; // d1 | stack - 0x3380
  let mut v24: u64; // q1 | stack - 0x3378
  let mut v25: u64; // d2 | stack - 0x3370
  let mut v26: u64; // q2 | stack - 0x3368
  let mut v27: u64; // d3 | stack - 0x3360
  let mut v28: u64; // q3 | stack - 0x3358
  let mut v29: i64; // stack - 0x3340 | stack - 0x33e8 | x10 | x8
  let mut v30: u64; // stack - 0x3338 | stack - 0x33d8 | x1 | x9
  let mut v31: u64; // stack - 0x3330 | stack - 0x33e0 | x2 | x9
  let mut v32: u64; // stack - 0x3328 | stack - 0x33f0 | x0 | x9
  let mut v33: *mut u64; // stack - 0x3320 | x8
  let mut v34: u32; // stack - 0x330c
  let mut v35: i64; // stack - 0x3308 | x0
  let mut v36: u64; // stack - 0x3300 | x11 | x25
  let mut v37: u32; // stack - 0x32f8 | w8
  let mut v38: u32; // stack - 0x32f4
  let mut v39: [u8; 16]; // q0 | stack - 0x32f0 | stack - 0xa0
  let mut v40: i64; // stack - 0x32d0 | stack - 0x80 | x12 | x9
  let mut v41: u8; // stack - 0x32c8 | w12
  let mut v42: u32; // stack - 0x32c7 | stack - 0xa5 | stack - 0xa8 | w13 | w9
  let mut v43: [u8; 3]; // stack - 0x32c3 | stack - 0xa4
  let mut v44: u64; // stack - 0x3060
  let mut v45: u64; // stack - 0x2060
  let mut v46: u64; // stack - 0x1060
  let mut v47: u64; // stack - 0xf0 | x8
  let mut v48: i64; // stack - 0xe8 | x8
  let mut v49: u64; // stack - 0xe0
  let mut v50: u64; // stack - 0xd8
  let mut v51: u64; // stack - 0xd0
  let mut v52: [u8; 3]; // stack - 0x32c3 | stack - 0xa4
  let mut v53: [u8; 16]; // d0 | q0 | stack - 0x32f0 | stack - 0x98 | stack - 0xa0
  let mut v54: [u8; 16]; // d1 | q1 | stack - 0x32e0 | stack - 0x88 | stack - 0x90
  let mut v55: i64; // stack - 0x32d0 | stack - 0x80 | x12 | x9
  
  v46 = 0;
  v45 = 0;
  v44 = 0;
  if __RNvMsB_NtCs3D23YHuNlAj_7deltadb6clientNtB5_14BufferSnapshot17anchor_is_visible(a1,a3) & 1 != 0 {
    v14 = __RNvMsB_NtCs3D23YHuNlAj_7deltadb6clientNtB5_14BufferSnapshot14resolve_anchor(a1,a3);
    v12 = SUB168(v14,8);
    if SUB168(v14,0) & 1 != 0 {
      __RNvMs8_NtCsd3o7nXBhynO_6thread16transcript_indexNtB5_14ThreadSnapshot31turn_boundaries_rev_from_offset(&mut v3,a2,v12);
      __RNCNvMs8_NtCsd3o7nXBhynO_6thread16transcript_indexNtB7_14ThreadSnapshot31turn_boundaries_rev_from_offset0B9_(&mut v4,&mut v3);
      v2 = v37;
      if v4 == -1 {
        (*a0).field_0x0 = -1;
        if v37 != 0 {
          v13 = 0;
          v37 = 0;
          loop {
            if v6[v13] != 0xff {
              (**((*((v7 as i64 + v13) as *mut i64) + 0x20) as *mut *mut *const ()))(*((v7 as i64 + v13 + 0x18) as *mut u64),*((v7 as i64 + v13 + 8) as *mut u64),*((v7 as i64 + v13 + 0x10) as *mut u64));
            }
            if *((v8 as i64 + v13) as *mut u64) != 0xffffffffffffffff && 2 <= *((v8 as i64 + v13) as *mut u64) {
              (**((*((v8 as i64 + v13 + 8) as *mut i64) + 0x20) as *mut *mut *const ()))(*((v8 as i64 + v13 + 0x20) as *mut u64),*((v8 as i64 + v13 + 0x10) as *mut u64),*((v8 as i64 + v13 + 0x18) as *mut u64));
            }
            v13 += 800;
            if !(v2 as u64 * 800 - v13 != 0) {
              break;
            }
          }
        }
        if v47 == 0xffffffffffffffff || v47 <= 1 {
          return;
        }
        (**((v48 + 0x20) as *mut *mut *const ()))(v51,v49,v50);
        return;
      }
      v5 = *v33;
      v15 = v33[1];
      v16 = v33[2];
      v17 = v33[3];
      v18 = v33[4];
      v19 = v33[5];
      v20 = v33[6];
      v21 = v33[7];
      v22._0_16_ = *(&mut v33[8] as *mut [u8; 16]);
      v23 = v33[10];
      v24 = v33[0xb];
      v25 = v33[0xc];
      v26 = v33[0xd];
      v27 = v33[0xe];
      v28 = v33[0xf];
      if v37 != 0 {
        v13 = 0;
        v37 = 0;
        loop {
          if v6[v13] != 0xff {
            (**((*((v7 as i64 + v13) as *mut i64) + 0x20) as *mut *mut *const ()))(*((v7 as i64 + v13 + 0x18) as *mut u64),*((v7 as i64 + v13 + 8) as *mut u64),*((v7 as i64 + v13 + 0x10) as *mut u64));
          }
          if *((v8 as i64 + v13) as *mut u64) != 0xffffffffffffffff && 2 <= *((v8 as i64 + v13) as *mut u64) {
            (**((*((v8 as i64 + v13 + 8) as *mut i64) + 0x20) as *mut *mut *const ()))(*((v8 as i64 + v13 + 0x20) as *mut u64),*((v8 as i64 + v13 + 0x10) as *mut u64),*((v8 as i64 + v13 + 0x18) as *mut u64));
          }
          v13 += 800;
          if !(v2 as u64 * 800 - v13 != 0) {
            break;
          }
        }
      }
      if v47 != 0xffffffffffffffff && 1 < v47 {
        (**((v48 + 0x20) as *mut *mut *const ()))(v51,v49,v50);
      }
      if v4 != 1 {
        (*a0).field_0x0 = -1;
        if v4 == 0 {
          return;
        }
        (**((v29 + 0x20) as *mut *mut *const ()))(v32,v30,v31);
        return;
      }
      __RNvMs9_NtCsd3o7nXBhynO_6thread16transcript_indexNtB5_14ThreadSnapshot10turn_range(&mut v3,a2,&mut v5);
      if v3 & 1 != 0 {
        v1 = v36;
        v10 = __RNvMsB_NtCs3D23YHuNlAj_7deltadb6clientNtB5_14BufferSnapshot3len(a1);
        if v1 <= v10 {
          v10 = v1;
        }
        v11 = __RNvMsB_NtCs3D23YHuNlAj_7deltadb6clientNtB5_14BufferSnapshot19floor_char_boundary(a1,v10);
        v10 = __RNvMsB_NtCs3D23YHuNlAj_7deltadb6clientNtB5_14BufferSnapshot3len(a1);
        if v12 <= v10 {
          v10 = v12;
        }
        if ((__RNvMsB_NtCs3D23YHuNlAj_7deltadb6clientNtB5_14BufferSnapshot17line_start_offset(a1,v10) == v12 && (v9 = __RNvMsB_NtCs3D23YHuNlAj_7deltadb6clientNtB5_14BufferSnapshot10matches_at(a1,v12,0x1090f9f9a,0xf), v12 + 0xf <= v11)) && (v9 != 0)) {
          __RNvNtCsd3o7nXBhynO_6thread13comment_reply14parse_block_at(&mut v3,a1,v12,v11);
          v13 = CONCAT44(v34,v3);
          if v13 != -1 {
            v12 = CONCAT44(v38,v37);
            v53._0_16_ = v39._0_16_;
            v54._0_16_ = v6._0_16_;
            v55 = v40;
            v52 = v43;
            v53._0_8_ = SUB168(v39._0_16_,0); // branch-flip
            v53._8_8_ = SUB168(v39._0_16_,8);
            v54._0_8_ = SUB168(v6._0_16_,0);
            v54._8_8_ = SUB168(v6._0_16_,8);
            if v41 & 1 != 0 {
              (*a0).field_0x0 = v13;
              (*a0).field_0x8 = v35;
              (*a0).field_0x10 = v36;
              (*a0).field_0x18 = v12;
              (*a0).field_0x20 = v53._0_8_;
              (*a0).field_0x28 = v53._8_8_;
              (*a0).field_0x30 = v54._0_8_;
              (*a0).field_0x38 = v54._8_8_;
              (*a0).field_0x40 = v40;
              (*a0).field_0x48 = 1;
            }
            else {
              if ((a4 != 1 || (a5 <= v12)) || (v1 < a5)) {
                (*a0).field_0x0 = -1;
                if v13 == 0 {
                  return;
                }
                __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v35,v13 * 0x18,8);
                return;
              }
              (*a0).field_0x0 = v13;
              (*a0).field_0x8 = v35;
              (*a0).field_0x10 = v36;
              (*a0).field_0x18 = v12;
              (*a0).field_0x20 = v53._0_8_;
              (*a0).field_0x28 = v53._8_8_;
              (*a0).field_0x30 = v54._0_8_;
              (*a0).field_0x38 = v54._8_8_;
              (*a0).field_0x40 = v40;
              (*a0).field_0x48 = 0;
            }
            *((*a0).field_0x49 as *mut u32) = v42;
            (*a0).field_0x4c = CONCAT31(v43,v42._3_1_);
            return;
          }
        }
      }
    }
  }
  (*a0).field_0x0 = -1;
  return;
}
