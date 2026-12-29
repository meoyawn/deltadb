// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: delta_common::worktree_declarations::thread_worktree_declarations_for_threads::<&alloc::vec::Vec<thread::Thread>>
// Address: 0x1002f7f48; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RINvNtCs5yj3heXl1W2_12delta_common21worktree_declarations40thread_worktree_declarations_for_threadsRINtNtCshxvaOLs88l5_5alloc3vec3VecNtCsd3o7nXBhynO_6thread6ThreadEECs8hsSsqM5tuH_9delta_app(mut a0: *mut i64, mut a1: *mut ()) // return-dupe x2
{
  let mut v1: *mut i64; // tmp
  let mut v2: *mut [u8; 16]; // x8
  let mut v3: *mut [u8; 16]; // tmp
  let mut v4: i64; // x22
  let mut v5: i64; // x28
  let mut v6: u8; // stack - 0x130 | w9
  let mut v7: *mut i64; // stack - 0x1d8 | x19 | x21
  let mut v8: i64; // x21
  let mut v9: i64; // x20
  let mut v10: i64; // stack - 0x138 | stack - 0x1e0 | x22
  let mut v11: i64; // stack - 0x138 | stack - 0x1e0 | x22 | x8
  let mut v12: i64; // stack - 0x88 | x1 | x8
  let mut v13: [u8; 16]; // q0 | stack - 0xc0
  let mut v14: i64; // stack - 0x88 | stack - 0xa0 | x1 | x8
  let mut v15: i64; // d0 | stack - 0x1c8 | x8
  let mut v16: u64; // x19 | x20 | x25 | x8
  let mut v17: i64; // stack - 0x1b8 | x0 | x20 | x24 | x8
  let mut v18: *mut i64; // x9
  let mut v19: *mut i64; // stack - 0x1d0 | x10 | x19 | x8
  let mut v20: *mut i64; // stack - 0x1d8 | x19 | x20 | x21 | x23
  let mut v21: *mut u64; // x20
  let mut v22: i64; // stack - 0x1b8 | stack - 0x1f0 | x19 | x23
  let mut v23: *mut i64; // x20 | x23
  let mut v24: i64; // stack - 0x1f8 | x24
  let mut v25: i64; // q0 | stack - 0x1c0 | x8 | x9
  let mut v26: i64; // stack - 0x1b8 | x19 | x24 | x8
  let mut v27: u64; // d0 | stack - 0x1b0
  let mut v28: u64; // q0 | stack - 0x1a8
  let mut v29: u64; // d1 | stack - 0x1a0
  let mut v30: u64; // q1 | stack - 0x198
  let mut v31: [u8; 16]; // q0 | q1 | stack - 0x10f | stack - 0x190
  let mut v32: u64; // d0 | d1 | stack - 0x180 | stack - 0xff
  let mut v33: u64; // q0 | q1 | stack - 0x178 | stack - 0xf7
  let mut v34: u64; // d0 | d1 | stack - 0x170 | stack - 0xef
  let mut v35: u64; // q0 | q1 | stack - 0x168 | stack - 0xe7
  let mut v36: u64; // d0 | d1 | stack - 0x160 | stack - 0xdf
  let mut v37: [u8; 7]; // stack - 0x158 | stack - 0xd7
  let mut v38: u8; // stack - 0x151 | stack - 0xd0
  let mut v39: [u8; 7]; // stack - 0x150 | stack - 0xcf
  let mut v40: u8; // stack - 0x149
  let mut v41: [u8; 7]; // stack - 0x148
  let mut v42: u8; // stack - 0x141
  let mut v43: [u8; 7]; // stack - 0x140
  let mut v44: u8; // stack - 0x130 | w9
  let mut v45: [u8; 7]; // stack - 0x12f
  let mut v46: i64; // stack - 0x128 | x9
  let mut v47: u8; // stack - 0x120
  let mut v48: [u8; 7]; // stack - 0x11f
  let mut v49: i64; // stack - 0x118 | x8
  let mut v50: u8; // stack - 0x110
  let mut v51: [u8; 7]; // stack - 0x10f
  let mut v52: u64; // stack - 0x108 | x2
  let mut v53: u8; // stack - 0x100
  let mut v54: [u8; 7]; // stack - 0xff
  let mut v55: u8; // stack - 0xf8
  let mut v56: [u8; 7]; // stack - 0xf7
  let mut v57: u8; // stack - 0xf0
  let mut v58: [u8; 7]; // stack - 0xef
  let mut v59: u8; // stack - 0xe8
  let mut v60: [u8; 7]; // stack - 0xe7
  let mut v61: u8; // stack - 0xe0
  let mut v62: u64; // d0 | d1 | stack - 0x160 | stack - 0xdf
  let mut v63: [u8; 7]; // stack - 0x158 | stack - 0xd7
  let mut v64: u8; // stack - 0x151 | stack - 0xd0
  let mut v65: [u8; 7]; // stack - 0x150 | stack - 0xcf
  let mut v66: u64; // q0 | stack - 0xc8 | x8
  let mut v67: [u8; 16]; // q1 | stack - 0xb0
  let mut v68: i64; // stack - 0x80 | stack - 0x98 | x0 | x8
  let mut v69: u64; // stack - 0x78 | stack - 0x90 | x9
  let mut v70: i64; // stack - 0x80 | x0 | x8
  let mut v71: u64; // stack - 0x78 | x9
  
  v15 = 0;
  v25 = 0x10;
  v26 = 0;
  if *((a1 as i64 + 0x10) as *mut i64) != 0 {
    v22 = *((a1 as i64 + 8) as *mut i64);
    v24 = v22 + *((a1 as i64 + 0x10) as *mut i64) * 0x1420;
    loop {
      __RNvMsa_NtCsd3o7nXBhynO_6thread9worktreesNtB7_6Thread21shared_worktree_stubs(&mut v11,v22);
      v10 = v11;
      v7 = CONCAT71(v45,v44) as *mut i64;
      if v11 == -1 {
        *a0 = -1;
        a0[1] = v7 as i64;
        v11 = -1;
        v22 = v26;
// label_1002f8384:
        v26 = v22;
        if v22 != 0 {
          v21 = (v25 + 0x10) as *mut u64;
          loop {
            if v21[-2] != 0 {
              (**((v21[-2] + 0x20) as *mut *mut *const ()))(v21[1],v21[-1],*v21);
            }
            v21 = &mut v21[8];
            v22 -= 1;
            if !(v22 != 0) {
              break;
            }
          }
        }
        if v15 == 0 {
          return;
        }
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v25,v15 << 6,0x10);
        return;
      }
      v16 = v46 * 0x90;
      v19 = &mut v7[v46 * 0x12];
      v20 = v7; // branch-flip
      if v46 != 0 {
        v23 = &mut v7[0x18];
        loop {
          v16 -= 0x90;
          v4 = *v20;
          v5 = v20[1];
          v1 = &mut v20[2];
          v6 = *(&mut v20[3] as *mut u8);
          v34 = *((v20 as i64 + 0x59) as *mut u64);
          v35 = *((v20 as i64 + 0x61) as *mut u64);
          v36 = *((v20 as i64 + 0x69) as *mut u64);
          v38 = ((*((v20 as i64 + 0x71) as *mut u64) as u64) >> 0x38) as u8;
          v37 = *((v20 as i64 + 0x71) as *mut u64) as [u8; 7];
          v40 = ((*((v20 as i64 + 0x79) as *mut u64) as u64) >> 0x38) as u8;
          v39 = *((v20 as i64 + 0x79) as *mut u64) as [u8; 7];
          v41 = *((v20 as i64 + 0x81) as *mut u64) as [u8; 7];
          v18 = &mut v20[0x11];
          v2 = (v20 as i64 + 0x19) as *mut [u8; 16];
          v27 = *(*v2 as *mut u64);
          v28 = *((v20 as i64 + 0x21) as *mut u64);
          v3 = (v20 as i64 + 0x29) as *mut [u8; 16];
          v29 = *(*v3 as *mut u64);
          v30 = *((v20 as i64 + 0x31) as *mut u64);
          v31._0_16_ = *((v20 as i64 + 0x39) as *mut [u8; 16]);
          v32 = *((v20 as i64 + 0x49) as *mut u64);
          v33 = *((v20 as i64 + 0x51) as *mut u64);
          v20 = &mut v20[0x12];
          v43 = ((*v18 as u64) >> 8) as [u8; 7];
          v42 = *v18 as u8;
          if v6 == 0x2 {
            /* kuna: unstructured goto to label_1002f8190 */ panic!("kuna: unstructured goto to label_1002f8190");
          }
          v66 = CONCAT71(v41,v40);
          v65 = v39;
          v59 = ((v34 as u64) >> 0x38) as u8;
          v58 = v34 as [u8; 7];
          v61 = ((v35 as u64) >> 0x38) as u8;
          v60 = v35 as [u8; 7];
          v55 = ((v32 as u64) >> 0x38) as u8;
          v54 = v32 as [u8; 7];
          v57 = ((v33 as u64) >> 0x38) as u8;
          v56 = v33 as [u8; 7];
          v47 = ((v28 as u64) >> 0x38) as u8;
          v46 = SUB168(*v2,7);
          v45 = v27 as [u8; 7];
          v50 = ((v30 as u64) >> 0x38) as u8;
          v49 = SUB168(*v3,7);
          v48 = v29 as [u8; 7];
          v53 = SUB161(v31._0_16_,0xf);
          v52 = SUB168(v31._0_16_,7);
          v51 = SUB167(v31._0_16_,0);
          v8 = CONCAT71(v56,v55);
          v9 = CONCAT71(v58,v57);
          v11 = *v1;
          v44 = v6;
          v62 = v36;
          v63 = v37;
          v64 = v38;
          if v26 != 0 {
            v17 = v26 << 6;
            v18 = (v25 + 0x30) as *mut i64;
            loop {
              if (v18[-1] == v5 && v18[-2] == v4 && (v18[1] == v9 && *v18 == v8)) {
                /* kuna: unstructured goto to label_1002f80ec */ panic!("kuna: unstructured goto to label_1002f80ec");
              }
              v18 = &mut v18[8];
              v17 -= 0x40;
              if !(v17 != 0) {
                break;
              }
            }
          }
          v12 = 0;
          v70 = 1;
          v71 = 0;
          v17 = __RINvXs_NtCs3D23YHuNlAj_7deltadb4stubINtB5_4StubNtCsd3o7nXBhynO_6thread10ThreadDataENtCscrEF41KkH36_9versioned9Versioned16encode_versionedINtNtCshxvaOLs88l5_5alloc3vec3VechEECs8hsSsqM5tuH_9delta_app(&mut v11,&mut v12);
          if v17 != 0 {
            if v12 != 0 {
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v70,v12,1);
            }
            *a0 = -1;
            a0[1] = v17;
// label_1002f8274:
            if 2 <= v66 {
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(CONCAT71(v60,v59),v66 << 5,8);
            }
            (**((v49 + 0x20) as *mut *mut *const ()))(CONCAT71(v54,v53),CONCAT71(v51,v50),v52);
            if v19 != v20 {
              v16 /= 0x90;
              loop {
                if 2 <= (v23[10] as u64) {
                  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v23[6],v23[10] << 5,8);
                }
                v20 = &mut v23[0x12];
                (**((*v23 + 0x20) as *mut *mut *const ()))(v23[3],v23[1],v23[2]);
                v16 -= 1;
                v23 = v20;
                if !(v16 != 0) {
                  break;
                }
              }
            }
            v22 = v26;
            if v10 != 0 {
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v7,v10 * 0x90,0x10);
              v22 = v26;
            }
            /* kuna: unstructured goto to label_1002f8384 */ panic!("kuna: unstructured goto to label_1002f8384");
          }
          if v12 == -1 {
            *a0 = -1;
            a0[1] = v70;
            /* kuna: unstructured goto to label_1002f8274 */ panic!("kuna: unstructured goto to label_1002f8274");
          }
          v14 = v12;
          v68 = v70;
          v69 = v71;
          __RNvXsE_NtCs4z3ic4TTpvl_5bytes5bytesNtB5_5BytesINtNtCs8Mbv00yxnRz_4core7convert4FromINtNtCshxvaOLs88l5_5alloc3vec3VechEE4from(v13,&mut v14);
          v17 = v26;
          if v26 == v15 {
            __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecNtCshvfOvuTnwyl_21delta_remote_protocol14ThreadWorktreeE8grow_oneCs5yj3heXl1W2_12delta_common(&mut v15);
          }
          v2 = (v25 + v17 * 0x40) as *mut [u8; 16];
          *v2 = v13._0_16_;
          v2[1] = v67._0_16_;
          *(v2[2] as *mut i64) = v4;
          *(&mut v2[2][8] as *mut i64) = v5;
          *(v2[3] as *mut i64) = v8;
          *(&mut v2[3][8] as *mut i64) = v9;
          v26 = v17 + 1;
// label_1002f80ec:
          if 2 <= v66 {
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(CONCAT71(v60,v59),v66 << 5,8);
          }
          (**((v49 + 0x20) as *mut *mut *const ()))(CONCAT71(v54,v53),CONCAT71(v51,v50),v52);
          v23 = &mut v23[0x12];
          if !(v20 != v19) {
            break;
          }
        }
      }
      else {
// label_1002f8190:
        if v19 as i64 - v20 as i64 != 0 {
          v16 = (v19 as i64 - v20 as i64) as u64 / 0x90;
          v20 = &mut v20[8];
          loop {
            if 2 <= (v20[8] as u64) {
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v20[4],v20[8] << 5,8);
            }
            v19 = &mut v20[0x12];
            (**((v20[-2] + 0x20) as *mut *mut *const ()))(v20[1],v20[-1],*v20);
            v16 -= 1;
            v20 = v19;
            if !(v16 != 0) {
              break;
            }
          }
        }
      }
      if v10 != 0 {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v7,v10 * 0x90,0x10);
      }
      v22 += 0x1420;
      if !(v22 != v24) {
        break;
      }
    }
  }
  *a0 = v15;
  a0[1] = v25;
  a0[2] = v26;
  return;
}
