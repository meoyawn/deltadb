// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: worktree_mount::write_state_changes
// Address: 0x102f2d5c0; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvCs22YO9kUvf1T_14worktree_mount19write_state_changes(mut a0: u64, mut a1: *mut (), mut a2: *mut struct_137, mut a3: *mut struct_137) -> *mut i64 // return-dupe
{
  let mut v1: u32; // w8
  let mut v2: i32; // tmp
  let mut v3: u64; // q0 | ram 0x106fe7208 | stack - 0x108 | stack - 0x128
  let mut v4: u64; // q0 | ram 0x106fe7208 | stack - 0x128
  let mut v5: i64; // stack - 0xa8 | stack - 0xe8 | x25
  let mut v6: [u8; 16]; // d0 | q0 | stack - 0x90 | x24 | x8
  let mut v7: [u8; 16]; // d0 | q0 | q1 | ram 0x106fe7200 | ram 0x106fe7208 | stack - 0x108 | stack - 0x110 | stack - 0x128 | stack - 0x130 | stack - 0xa8 | stack - 0xe8 | stack - 0xf0 | x1 | x25 | x8
  let mut v8: *mut i64; // stack - 0xa0 | stack - 0xe0 | x0 | x26 | x8
  let mut v9: *mut i64; // stack - 0xc0 | x8
  let mut v10: [u8; 9]; // stack - 0x69
  let mut v11: *mut i64; // stack - 0x100 | x0 | x1 | x10 | x12 | x21 | x24 | x26 | x27 | x9
  let mut v12: *mut (); // x1
  let mut v13: u64; // x2 | x27 | x8
  let mut v14: *mut *const (); // pc | stack - 0xf8 | x8
  let mut v15: i64; // d0 | x2 | x22 | x24 | x25 | x8 | x9
  let mut v16: *mut (); // x8
  let mut v17: u64; // x8 | x9
  let mut v18: *mut i64; // stack - 0xa0 | x0 | x26 | x9
  let mut v19: *mut i64; // stack - 0x100 | x10 | x12 | x21 | x26 | x27 | x9
  let mut v20: u8; // b0 | d0 | h0 | h1 | s0 | w10
  let mut v21: *mut i64; // x0 | x10 | x26
  let mut v22: u64; // x10 | x3
  let mut v23: u64; // x10 | x11
  let mut v24: u64; // x11 | x13
  let mut v25: u64; // x12 | x25
  let mut v26: u8; // b0 | d0 | h0 | s0 | w13 | w21
  let mut v27: u64; // x14
  let mut v28: u64; // x22 | x23 | x28
  let mut v29: *mut i64; // x20 | x22 | x23 | x26 | x27
  let mut v30: i64; // x20 | x22 | x25 | x28
  let mut v31: i64; // d0 | stack - 0xa8 | stack - 0xe8 | x1 | x25 | x28 | x8 | x9
  let mut v32: i64; // d0 | x1 | x8 | x9
  let mut v33: u64; // d0 | d1 | ram 0x106fe7200 | stack - 0x110 | stack - 0x130
  let mut v34: u64; // d0 | d1 | ram 0x106fe7200 | stack - 0x130 | stack - 0x98 | stack - 0xd8 | x19
  let mut v35: u8; // h1 | s1
  let mut v36: u8; // s1
  let mut v37: u8; // d1 | s1
  let mut v38: u8; // d1
  let mut v39: u8; // d1
  let mut v40: u8; // d1
  let mut v41: u8; // d1
  let mut v42: [u8; 16]; // q0 | ram 0x10776b700 | stack - 0x120 | stack - 0xd8 | x1:x0
  let mut v43: [u8; 16]; // x1:x0
  let mut v44: [u8; 16]; // q0 | ram 0x10776b700 | stack - 0x120 | stack - 0x98 | stack - 0xd8 | x19 | x8
  let mut v45: u64; // stack - 0x90 | stack - 0xc8 | x1 | x21 | x8
  let mut v46: u64; // stack - 0x80 | stack - 0xb8 | x9
  let mut v47: *mut i64; // stack - 0xa0 | x26
  let mut v48: u64; // stack - 0x98 | stack - 0xd8 | x19
  let mut v49: u64; // stack - 0x80 | x9
  
  v30 = (*a2).field_0x18;
  v14 = *((a1 as i64 + 0x40) as *mut *mut *const ());
  if v30 != 0 {
    v29 = (*a2).field_0x0;
    v19 = &mut v29[1];
    v31 = *v29;
    v28 = CONCAT17(-(0 <= v31),CONCAT16(-(b'\0' <= (((v31 as u64) >> 0x30) as u8)),CONCAT15(-(b'\0' <= (((v31 as u64) >> 0x28) as u8)),CONCAT14(-(b'\0' <= (((v31 as u64) >> 0x20) as u8)),CONCAT13(-(b'\0' <= (((v31 as u64) >> 0x18) as u8)),CONCAT12(-(b'\0' <= (((v31 as u64) >> 0x10) as u8)),CONCAT11(-(b'\0' <= (((v31 as u64) >> 8) as u8)),-(b'\0' <= (v31 as u8))))))))) & 0x8080808080808080;
    loop {
      while v28 == 0 {
        v11 = &mut v19[1];
        v31 = *v19;
        v29 = &mut v29[-0x178];
        v28 = CONCAT17(-(0 <= v31),CONCAT16(-(b'\0' <= (((v31 as u64) >> 0x30) as u8)),CONCAT15(-(b'\0' <= (((v31 as u64) >> 0x28) as u8)),CONCAT14(-(b'\0' <= (((v31 as u64) >> 0x20) as u8)),CONCAT13(-(b'\0' <= (((v31 as u64) >> 0x18) as u8)),CONCAT12(-(b'\0' <= (((v31 as u64) >> 0x10) as u8)),CONCAT11(-(b'\0' <= (((v31 as u64) >> 8) as u8)),-(b'\0' <= (v31 as u8))))))))) & 0x8080808080808080;
        v19 = v11;
      }
      v13 = (v28 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v28 >> 7 & 0xff00ff00ff00ff) << 8;
      v13 = (v13 & 0xffff0000ffff0000) >> 0x10 | (v13 & 0xffff0000ffff) << 0x10;
      v2 = ((LZCOUNT(v13 >> 0x20 | v13 << 0x20) as u64) >> 3) as i32;
      if __RINvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB6_7HashMapNtCs22YO9kUvf1T_14worktree_mount14MountRecordKeyNtBQ_19WorktreeMountRecordINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE12contains_keyBO_EBQ_(a3,&mut v29[-v2 as i64 * 0x2f + -0x2f]) & 1 == 0 {
        v5 = 0;
        v47 = 0x1 as *mut i64;
        v48 = 0;
        v49 = 0x60000020;
        v6._8_8_ = 0x10967fd68;
        v6._0_8_ = &mut v5 as u64;
        v15 = v29[-v2 as i64 * 0x2f + -0x2b];
        v31 = v29[-v2 as i64 * 0x2f + -0x2a];
        if __RNvXsi_NtCs8Mbv00yxnRz_4core3fmteNtB5_7Display3fmt(v15 + 0x10,v31,v6) != 0 {
          __RNvNtCs8Mbv00yxnRz_4core6result13unwrap_failed(_a_Display_implementation_returned_an_error_unexpectedlyErrorMountNamespacedirectory_nameAbsPathBufMountRecordKey_,0x37,v10,0x10967f9d0,0x10967fd98);
          __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0x10); // return-dupe, warn: funcboundflow: fall-through reached the next function entry; truncating flow here
        }
        v34 = v48;
        v18 = v47;
        v31 = v5;
        __RNvYNtNtCs3D23YHuNlAj_7deltadb7history10WorktreeIdNtCscrEF41KkH36_9versioned9Versioned19serialize_versionedCs22YO9kUvf1T_14worktree_mount(v6,&mut v29[-v2 as i64 * 0x2f + -0x2f]);
        v11 = v6._8_8_ as *mut i64;
        if v6._0_8_ != 0xffffffffffffffff { // branch-flip
          v7._8_8_ = v31;
          v7._0_8_ = 3;
          v8 = v18;
          v44._8_8_ = 4;
          v44._0_8_ = v34;
          v45 = v6._0_8_;
          v9 = v6._8_8_ as *mut i64;
          v46 = v49;
          v42 = (*v14)(a0,0x107e6a553,0x50,v7,2);
          v11 = SUB168(v42,8);
          if SUB168(v42,0) & 1 == 0 {
            if 3 <= (v7._0_8_ as u64) {
              if (v7._0_8_ != 3 && (v7._8_8_ == -1)) {
                v31 = *v8;
                *v8 = v31 + -1;
                if v31 + -1 == 0 {
                  __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection17ExternalBlobValueEL_E9drop_slowBK_(&mut v8);
                }
              }
              else if v7._8_8_ != 0 {
                __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v8,v7._8_8_,1);
              }
            }
            if 3 <= (v44._8_8_ as u64) {
              if (v44._8_8_ != 3 && (v45 == 0xffffffffffffffff)) {
                v31 = *v9;
                *v9 = v31 + -1;
                if v31 + -1 == 0 {
                  __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection17ExternalBlobValueEL_E9drop_slowBK_(&mut v9);
                }
              }
              else if v45 != 0 {
                __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v9,v45,1);
              }
            }
            /* kuna: unstructured goto to label_102f2d63c */ panic!("kuna: unstructured goto to label_102f2d63c");
          }
          if 3 <= (v7._0_8_ as u64) {
            if (v7._0_8_ != 3 && (v7._8_8_ == -1)) {
              v31 = *v8;
              *v8 = v31 + -1;
              if v31 + -1 == 0 {
                __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection17ExternalBlobValueEL_E9drop_slowBK_(&mut v8);
              }
            }
            else if v7._8_8_ != 0 {
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v8,v7._8_8_,1);
            }
          }
          if 3 <= (v44._8_8_ as u64) {
            if (v44._8_8_ != 3 && (v45 == 0xffffffffffffffff)) {
              v31 = *v9;
              *v9 = v31 + -1;
              if v31 + -1 == 0 {
                __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection17ExternalBlobValueEL_E9drop_slowBK_(&mut v9);
                if v11 != core::ptr::null_mut__ {
                  return v11;
                }
                /* kuna: unstructured goto to label_102f2d63c */ panic!("kuna: unstructured goto to label_102f2d63c");
              }
            }
            else if v45 != 0 {
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v9,v45,1);
            }
          }
        }
        else if v31 != 0 {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v18,v31,1);
        }
        if v11 != core::ptr::null_mut__ {
          return v11;
        }
      }
// label_102f2d63c:
      v28 = v28 - 1 & v28;
      v30 -= 1;
      if !(v30 != 0) {
        break;
      }
    }
  }
  v30 = (*a3).field_0x18;
  if v30 != 0 {
    v29 = (*a3).field_0x0;
    v19 = &mut v29[1];
    v31 = *v29;
    v28 = CONCAT17(-(0 <= v31),CONCAT16(-(b'\0' <= (((v31 as u64) >> 0x30) as u8)),CONCAT15(-(b'\0' <= (((v31 as u64) >> 0x28) as u8)),CONCAT14(-(b'\0' <= (((v31 as u64) >> 0x20) as u8)),CONCAT13(-(b'\0' <= (((v31 as u64) >> 0x18) as u8)),CONCAT12(-(b'\0' <= (((v31 as u64) >> 0x10) as u8)),CONCAT11(-(b'\0' <= (((v31 as u64) >> 8) as u8)),-(b'\0' <= (v31 as u8))))))))) & 0x8080808080808080;
    loop {
      while v28 == 0 {
        v11 = &mut v19[1];
        v31 = *v19;
        v29 = &mut v29[-0x178];
        v28 = CONCAT17(-(0 <= v31),CONCAT16(-(b'\0' <= (((v31 as u64) >> 0x30) as u8)),CONCAT15(-(b'\0' <= (((v31 as u64) >> 0x28) as u8)),CONCAT14(-(b'\0' <= (((v31 as u64) >> 0x20) as u8)),CONCAT13(-(b'\0' <= (((v31 as u64) >> 0x18) as u8)),CONCAT12(-(b'\0' <= (((v31 as u64) >> 0x10) as u8)),CONCAT11(-(b'\0' <= (((v31 as u64) >> 8) as u8)),-(b'\0' <= (v31 as u8))))))))) & 0x8080808080808080;
        v19 = v11;
      }
      v13 = (v28 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v28 >> 7 & 0xff00ff00ff00ff) << 8;
      v13 = (v13 & 0xffff0000ffff0000) >> 0x10 | (v13 & 0xffff0000ffff) << 0x10;
      v2 = ((LZCOUNT(v13 >> 0x20 | v13 << 0x20) as u64) >> 3) as i32;
      v11 = __RINvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB6_7HashMapNtCs22YO9kUvf1T_14worktree_mount14MountRecordKeyNtBQ_19WorktreeMountRecordINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE3getBO_EBQ_(a2,&mut v29[-v2 as i64 * 0x2f + -0x2f]) as *mut i64;
      if (((v11 != core::ptr::null_mut__ && (v13 = v11[8], v13 == v29[-v2 as i64 * 0x2f + -0x21])) && (v12 = v29[-v2 as i64 * 0x2f + -0x22] as *mut (), v16 = v11[7] as *mut (), memcmp(v16,v12,v13) == 0)) && (v31 = v11[0xb], v31 == v29[-v2 as i64 * 0x2f + -0x1e])) {
        if v31 != 0 {
          v18 = v29[-v2 as i64 * 0x2f + -0x1f] as *mut i64;
          v21 = v11[10] as *mut i64;
          loop {
            if (*v21 != *v18 || v21[1] != v18[1]) || *(&mut v21[2] as *mut i32) != *(&mut v18[2] as *mut i32) {
              /* kuna: unstructured goto to label_102f2db0c */ panic!("kuna: unstructured goto to label_102f2db0c");
            }
            v18 = (v18 as i64 + 0x14) as *mut i64;
            v21 = (v21 as i64 + 0x14) as *mut i64;
            v31 -= 1;
            if !(v31 != 0) {
              break;
            }
          }
        }
        if v11[0x28] != v29[-v2 as i64 * 0x2f + -1] || v11[0x27] != v29[-v2 as i64 * 0x2f + -2] {
          /* kuna: unstructured goto to label_102f2db0c */ panic!("kuna: unstructured goto to label_102f2db0c");
        }
        if v11[0xc] != -1 {
          if v29[-v2 as i64 * 0x2f + -0x1d] != -1 {
            v31 = v11[0xd];
            v32 = v11[0xe];
            v15 = v29[-v2 as i64 * 0x2f + -0x1c];
            v22 = v29[-v2 as i64 * 0x2f + -0x1b];
            if __RNvXsW_NtCs82bWklYMk3w_3std4pathNtB5_7PathBufNtNtCs8Mbv00yxnRz_4core3cmp9PartialEq2eq(v31,v32,v15,v22) != 0 {
              /* kuna: unstructured goto to label_102f2da00 */ panic!("kuna: unstructured goto to label_102f2da00");
            }
          }
          /* kuna: unstructured goto to label_102f2db0c */ panic!("kuna: unstructured goto to label_102f2db0c");
        }
        if v29[-v2 as i64 * 0x2f + -0x1d] != -1 {
          /* kuna: unstructured goto to label_102f2db0c */ panic!("kuna: unstructured goto to label_102f2db0c");
        }
// label_102f2da00:
        if *(&mut v11[0x19] as *mut u8) != 0x2 {
          if (*(&mut v29[-v2 as i64 * 0x2f + -0x10] as *mut u8) != 0x2 && (__RNvXs2_NtCs3D23YHuNlAj_7deltadb4stubINtB5_4StubNtNtB7_8worktree8WorktreeENtNtCs8Mbv00yxnRz_4core3cmp9PartialEq2eqCs22YO9kUvf1T_14worktree_mount(&mut v11[0x18],&mut v29[-v2 as i64 * 0x2f + -0x11]) != 0)) {
            /* kuna: unstructured goto to label_102f2da3c */ panic!("kuna: unstructured goto to label_102f2da3c");
          }
          /* kuna: unstructured goto to label_102f2db0c */ panic!("kuna: unstructured goto to label_102f2db0c");
        }
        if *(&mut v29[-v2 as i64 * 0x2f + -0x10] as *mut u8) != 0x2 {
          /* kuna: unstructured goto to label_102f2db0c */ panic!("kuna: unstructured goto to label_102f2db0c");
        }
// label_102f2da3c:
        v1 = *(&mut v29[-v2 as i64 * 0x2f + -0x29] as *mut u32);
        if *v11 == 1 {
          if (v1 & 1 != 0 && (__RNvXsB_CsbBzRLphz2l6_8smallvecINtB5_8SmallVecANtNtCs3D23YHuNlAj_7deltadb7history12DeltaBatchIdj1_ENtNtCs8Mbv00yxnRz_4core3cmp9PartialEq2eqCs22YO9kUvf1T_14worktree_mount(&mut v11[1],&mut v29[-v2 as i64 * 0x2f + -0x28]) != 0)) {
            /* kuna: unstructured goto to label_102f2da70 */ panic!("kuna: unstructured goto to label_102f2da70");
          }
          /* kuna: unstructured goto to label_102f2db0c */ panic!("kuna: unstructured goto to label_102f2db0c");
        }
        if v1 & 1 != 0 {
          /* kuna: unstructured goto to label_102f2db0c */ panic!("kuna: unstructured goto to label_102f2db0c");
        }
// label_102f2da70:
        v15 = v11[0x15];
        v31 = v29[-v2 as i64 * 0x2f + -0x14];
        if v15 == -2 {
          if v31 == -2 {
            /* kuna: unstructured goto to label_102f2da88 */ panic!("kuna: unstructured goto to label_102f2da88");
          }
          /* kuna: unstructured goto to label_102f2db0c */ panic!("kuna: unstructured goto to label_102f2db0c");
        }
        if (v31 == -2 || ((v15 != -1) != (v31 != -1))) {
          /* kuna: unstructured goto to label_102f2db0c */ panic!("kuna: unstructured goto to label_102f2db0c");
        }
        if (v15 != -1 && (v31 != -1)) {
          v31 = v11[0x16];
          v32 = v11[0x17];
          v15 = v29[-v2 as i64 * 0x2f + -0x13];
          v22 = v29[-v2 as i64 * 0x2f + -0x12];
          if __RNvXsW_NtCs82bWklYMk3w_3std4pathNtB5_7PathBufNtNtCs8Mbv00yxnRz_4core3cmp9PartialEq2eq(v31,v32,v15,v22) == 0 {
            /* kuna: unstructured goto to label_102f2db0c */ panic!("kuna: unstructured goto to label_102f2db0c");
          }
        }
// label_102f2da88:
        v13 = v11[0xf];
        v17 = v29[-v2 as i64 * 0x2f + -0x1a];
        if (v13 != 0xffffffffffffffff && (v17 != 0xffffffffffffffff)) {
          if __RNvXs1_NtCs22YO9kUvf1T_14worktree_mount15directory_mountNtB5_20DirectoryMountRecordNtNtCs8Mbv00yxnRz_4core3cmp9PartialEq2eq(&mut v11[0xf],&mut v29[-v2 as i64 * 0x2f + -0x1a]) & 1 == 0 {
            /* kuna: unstructured goto to label_102f2db0c */ panic!("kuna: unstructured goto to label_102f2db0c");
          }
        }
        else if v17 & v13 != 0xffffffffffffffff {
          /* kuna: unstructured goto to label_102f2db0c */ panic!("kuna: unstructured goto to label_102f2db0c");
        }
      }
      else {
// label_102f2db0c:
        if *(&mut v29[-v2 as i64 * 0x2f + -0x10] as *mut u8) != 0x2 {
          v6._0_16_ = *(&mut v29[-v2 as i64 * 0x2f + -9] as *mut [u8; 16]);
          v7._0_16_ = *(&mut v29[-v2 as i64 * 0x2f + -2] as *mut [u8; 16]);
          v11 = __RNvNtCs22YO9kUvf1T_14worktree_mount16worktree_storage15ensure_identity(a0,a1,v6,v7) as *mut i64;
          if v11 != core::ptr::null_mut__ {
            return v11;
          }
        }
        v11 = __RNvCs22YO9kUvf1T_14worktree_mount15write_mount_row(a0,a1,&mut v29[-v2 as i64 * 0x2f + -0x2f],&mut v29[-v2 as i64 * 0x2f + -0x29]) as *mut i64;
        if v11 != core::ptr::null_mut__ {
          return v11;
        }
      }
      v28 = v28 - 1 & v28;
      v30 -= 1;
      if !(v30 != 0) {
        break;
      }
    }
  }
  v4 = dat_106fe7208;
  v34 = dat_106fe7200;
  v19 = (*a2).field_0x20;
  v30 = (*a2).field_0x38;
  v29 = (*a3).field_0x20;
  if v30 != 0 { // branch-flip
    v18 = &mut v19[1];
    v31 = *v19;
    v28 = CONCAT17(-(0 <= v31),CONCAT16(-(b'\0' <= (((v31 as u64) >> 0x30) as u8)),CONCAT15(-(b'\0' <= (((v31 as u64) >> 0x28) as u8)),CONCAT14(-(b'\0' <= (((v31 as u64) >> 0x20) as u8)),CONCAT13(-(b'\0' <= (((v31 as u64) >> 0x18) as u8)),CONCAT12(-(b'\0' <= (((v31 as u64) >> 0x10) as u8)),CONCAT11(-(b'\0' <= (((v31 as u64) >> 8) as u8)),-(b'\0' <= (v31 as u8))))))))) & 0x8080808080808080;
    v31 = (*a3).field_0x38;
    v13 = (*a3).field_0x28;
    v11 = v19;
    v15 = v30;
    loop {
      while v28 == 0 {
        v21 = &mut v18[1];
        v32 = *v18;
        v11 = &mut v11[-0x11];
        v28 = CONCAT17(-(0 <= v32),CONCAT16(-(b'\0' <= (((v32 as u64) >> 0x30) as u8)),CONCAT15(-(b'\0' <= (((v32 as u64) >> 0x28) as u8)),CONCAT14(-(b'\0' <= (((v32 as u64) >> 0x20) as u8)),CONCAT13(-(b'\0' <= (((v32 as u64) >> 0x18) as u8)),CONCAT12(-(b'\0' <= (((v32 as u64) >> 0x10) as u8)),CONCAT11(-(b'\0' <= (((v32 as u64) >> 8) as u8)),-(b'\0' <= (v32 as u8))))))))) & 0x8080808080808080;
        v18 = v21;
      }
      v17 = (v28 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v28 >> 7 & 0xff00ff00ff00ff) << 8;
      v17 = (v17 & 0xffff0000ffff0000) >> 0x10 | (v17 & 0xffff0000ffff) << 0x10;
      v17 = (LZCOUNT(v17 >> 0x20 | v17 << 0x20) as u64) >> 3;
      if v31 != 0 {
        v32 = 0;
        v22 = *((v11 as i64 + v17 * -0x11 + -0x11) as *mut i64);
        v23 = *((v11 as i64 + v17 * -0x11 + -9) as *mut u64);
        v25 = (v23 ^ (((v22 * 0x517cc1b727220a95) as u64) >> 0x3b | v22 * 0x2f9836e4e44152a0)) * 0x517cc1b727220a95;
        v26 = (v25 >> 0x39) as u8;
        loop {
          v25 &= v13;
          v33 = *((v29 as i64 + v25) as *mut u64);
          v20 = ((v33 as u64) >> 8) as u8;
          v35 = ((v33 as u64) >> 0x10) as u8;
          v36 = ((v33 as u64) >> 0x18) as u8;
          v37 = ((v33 as u64) >> 0x20) as u8;
          v38 = ((v33 as u64) >> 0x28) as u8;
          v39 = ((v33 as u64) >> 0x30) as u8;
          v40 = ((v33 as u64) >> 0x38) as u8;
          v24 = CONCAT17(-(v40 == v26),CONCAT16(-(v39 == v26),CONCAT15(-(v38 == v26),CONCAT14(-(v37 == v26),CONCAT13(-(v36 == v26),CONCAT12(-(v35 == v26),CONCAT11(-(v20 == v26),-(v33 as u8 == v26)))))))) & 0x8080808080808080;
          while v24 != 0 {
            v27 = (v24 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v24 >> 7 & 0xff00ff00ff00ff) << 8;
            v27 = (v27 & 0xffff0000ffff0000) >> 0x10 | (v27 & 0xffff0000ffff) << 0x10;
            v27 = v25 + ((LZCOUNT(v27 >> 0x20 | v27 << 0x20) as u64) >> 3) & v13;
            if v23 == *((v29 as i64 + v27 * -0x11 + -9) as *mut u64) && v22 == *((v29 as i64 + v27 * -0x11 + -0x11) as *mut i64) {
              /* kuna: unstructured goto to label_102f2dd38 */ panic!("kuna: unstructured goto to label_102f2dd38");
            }
            v24 = v24 - 1 & v24;
          }
          if NEON_umaxv(CONCAT17(-(v40 == 0xff),CONCAT16(-(v39 == 0xff),CONCAT15(-(v38 == 0xff),CONCAT14(-(v37 == 0xff),CONCAT13(-(v36 == 0xff),CONCAT12(-(v35 == 0xff),CONCAT11(-(v20 == 0xff),-(v33 as u8 == 0xff)))))))),1) & 1 != 0 {
            break;
          }
          v32 += 8;
          v25 += v32;
        }
      }
      v6._0_16_ = *((v11 as i64 + v17 * -0x11 + -0x11) as *mut [u8; 16]);
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v21 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x10,1) as *mut i64;
      if v21 == core::ptr::null_mut__ {
        __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0x10);
      }
      *v21 = v6._0_8_;
      v21[1] = v6._8_8_;
      v7._8_8_ = v4;
      v7._0_8_ = v34;
      v8 = v21;
      v44._0_8_ = 0x10;
      v42 = (*v14)(a0,_DELETE_FROM_app_repository_checkout_preferences_WHERE_repository_id____mount_relative_path_should_have_a_final_componentgit_dir_component_should_be_a_valid_relative_pathallocation_directory_has_a_nameallocation_name_is_a_valid_path_componentmount_relative_path_has_a_leaf_componentbumped_mount_name_is_a_valid_path_componentJujutsu_metadata_component_should_be_a_valid_relative_pathgit_common_dir_has_no_repository_parentnamespace_hash_is_a_valid_path_componentcalled__Result::unwrap____on_an__Err__valuemount_relative_path_has_no_repository_namean_existing_relative_path_component_remains_validinternal_error__entered_unreachable_code__replica_preparation_stops_a_stale_mount_slot_,0x47,v7,1);
      if 3 <= (v7._0_8_ as u64) {
        if (v7._0_8_ != 3 && (v7._8_8_ == -1)) {
          v32 = *v8;
          *v8 = v32 + -1;
          if v32 + -1 == 0 {
            __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection17ExternalBlobValueEL_E9drop_slowBK_(&mut v8);
          }
        }
        else if v7._8_8_ != 0 {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v8,v7._8_8_,1);
        }
      }
      if (SUB168(v42,0) == 1 && (SUB168(v42,8) != core::ptr::null_mut__)) {
        return SUB168(v42,8);
      }
// label_102f2dd38:
      v28 = v28 - 1 & v28;
      v15 -= 1;
      v33 = dat_106fe7200;
      v3 = dat_106fe7208;
      v42 = dat_10776b700;
      if !(v15 != 0) {
        break;
      }
    }
  }
  else {
    v31 = (*a3).field_0x38;
    v33 = dat_106fe7200;
    v3 = dat_106fe7208;
    v42 = dat_10776b700;
  }
  if v31 == 0 {
    dat_106fe7200 = v33;
    dat_106fe7208 = v3;
    dat_10776b700 = v42;
    return core::ptr::null_mut__;
  }
  dat_10776b700 = v42;
  v13 = (*a2).field_0x28;
  v11 = &mut v29[1];
  v15 = *v29;
  v28 = CONCAT17(-(0 <= v15),CONCAT16(-(b'\0' <= (((v15 as u64) >> 0x30) as u8)),CONCAT15(-(b'\0' <= (((v15 as u64) >> 0x28) as u8)),CONCAT14(-(b'\0' <= (((v15 as u64) >> 0x20) as u8)),CONCAT13(-(b'\0' <= (((v15 as u64) >> 0x18) as u8)),CONCAT12(-(b'\0' <= (((v15 as u64) >> 0x10) as u8)),CONCAT11(-(b'\0' <= (((v15 as u64) >> 8) as u8)),-(b'\0' <= (v15 as u8))))))))) & 0x8080808080808080;
  dat_106fe7208 = v3;
  dat_106fe7200 = v33;
  loop {
    while v28 == 0 {
      v18 = &mut v11[1];
      v15 = *v11;
      v29 = &mut v29[-0x11];
      v28 = CONCAT17(-(0 <= v15),CONCAT16(-(b'\0' <= (((v15 as u64) >> 0x30) as u8)),CONCAT15(-(b'\0' <= (((v15 as u64) >> 0x28) as u8)),CONCAT14(-(b'\0' <= (((v15 as u64) >> 0x20) as u8)),CONCAT13(-(b'\0' <= (((v15 as u64) >> 0x18) as u8)),CONCAT12(-(b'\0' <= (((v15 as u64) >> 0x10) as u8)),CONCAT11(-(b'\0' <= (((v15 as u64) >> 8) as u8)),-(b'\0' <= (v15 as u8))))))))) & 0x8080808080808080;
      v11 = v18;
    }
    v17 = (v28 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v28 >> 7 & 0xff00ff00ff00ff) << 8;
    v17 = (v17 & 0xffff0000ffff0000) >> 0x10 | (v17 & 0xffff0000ffff) << 0x10;
    v17 = (LZCOUNT(v17 >> 0x20 | v17 << 0x20) as u64) >> 3;
    v15 = *((v29 as i64 + v17 * -0x11 + -0x11) as *mut i64);
    v25 = *((v29 as i64 + v17 * -0x11 + -9) as *mut u64);
    v26 = *((v29 as i64 + v17 * -0x11 + -1) as *mut u8);
    if v30 != 0 {
      v32 = 0;
      v17 = (v25 ^ (((v15 * 0x517cc1b727220a95) as u64) >> 0x3b | v15 * 0x2f9836e4e44152a0)) * 0x517cc1b727220a95;
      v20 = (v17 >> 0x39) as u8;
      loop {
        v17 &= v13;
        v34 = *((v19 as i64 + v17) as *mut u64);
        v35 = ((v34 as u64) >> 8) as u8;
        v36 = ((v34 as u64) >> 0x10) as u8;
        v37 = ((v34 as u64) >> 0x18) as u8;
        v38 = ((v34 as u64) >> 0x20) as u8;
        v39 = ((v34 as u64) >> 0x28) as u8;
        v40 = ((v34 as u64) >> 0x30) as u8;
        v41 = ((v34 as u64) >> 0x38) as u8;
        v23 = CONCAT17(-(v41 == v20),CONCAT16(-(v40 == v20),CONCAT15(-(v39 == v20),CONCAT14(-(v38 == v20),CONCAT13(-(v37 == v20),CONCAT12(-(v36 == v20),CONCAT11(-(v35 == v20),-(v34 as u8 == v20)))))))) & 0x8080808080808080;
        while v23 != 0 {
          v24 = (v23 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v23 >> 7 & 0xff00ff00ff00ff) << 8;
          v24 = (v24 & 0xffff0000ffff0000) >> 0x10 | (v24 & 0xffff0000ffff) << 0x10;
          v24 = v17 + ((LZCOUNT(v24 >> 0x20 | v24 << 0x20) as u64) >> 3) & v13;
          if v25 == *((v19 as i64 + v24 * -0x11 + -9) as *mut u64) && v15 == *((v19 as i64 + v24 * -0x11 + -0x11) as *mut i64) {
            if *((v19 as i64 + v24 * -0x11 + -1) as *mut u8) == v26 {
              /* kuna: unstructured goto to label_102f2ddc4 */ panic!("kuna: unstructured goto to label_102f2ddc4");
            }
            /* kuna: unstructured goto to label_102f2dec0 */ panic!("kuna: unstructured goto to label_102f2dec0");
          }
          v23 = v23 - 1 & v23;
        }
        if NEON_umaxv(CONCAT17(-(v41 == 0xff),CONCAT16(-(v40 == 0xff),CONCAT15(-(v39 == 0xff),CONCAT14(-(v38 == 0xff),CONCAT13(-(v37 == 0xff),CONCAT12(-(v36 == 0xff),CONCAT11(-(v35 == 0xff),-(v34 as u8 == 0xff)))))))),1) & 1 != 0 {
          break;
        }
        v32 += 8;
        v17 += v32;
      }
    }
// label_102f2dec0:
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v18 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x10,1) as *mut i64;
    if v18 == core::ptr::null_mut__ {
      __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0x10);
    }
    *v18 = v15;
    v18[1] = v25;
    v7._8_8_ = v3;
    v7._0_8_ = v33;
    v8 = v18;
    v44._0_16_ = v42;
    v45 = v26 as u64;
    v43 = (*v14)(a0,_INSERT_OR_REPLACE_INTO_app_repository_checkout_preferences_n__________repository_id__use_existing_checkout__n_________VALUES________,0x81,v7,2);
    if 3 <= (v7._0_8_ as u64) {
      if (v7._0_8_ != 3 && (v7._8_8_ == -1)) {
        v15 = *v8;
        *v8 = v15 + -1;
        if v15 + -1 == 0 {
          __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection17ExternalBlobValueEL_E9drop_slowBK_(&mut v8);
        }
      }
      else if v7._8_8_ != 0 {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v8,v7._8_8_,1);
      }
    }
    if 3 <= (v44._8_8_ as u64) {
      if (v44._8_8_ != 3 && (v45 == 0xffffffffffffffff)) {
        v15 = *v9;
        *v9 = v15 + -1;
        if v15 + -1 == 0 {
          __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcDNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection17ExternalBlobValueEL_E9drop_slowBK_(&mut v9);
        }
      }
      else if v45 != 0 {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v9,v45,1);
      }
    }
    if (SUB168(v43,0) == 1 && (SUB168(v43,8) != core::ptr::null_mut__)) {
      return SUB168(v43,8);
    }
// label_102f2ddc4:
    v28 = v28 - 1 & v28;
    v31 -= 1;
    if v31 == 0 {
      return core::ptr::null_mut__;
    }
  }
}
