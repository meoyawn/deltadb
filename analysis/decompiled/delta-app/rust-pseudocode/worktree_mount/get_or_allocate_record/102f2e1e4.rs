// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: worktree_mount::get_or_allocate_record
// Address: 0x102f2e1e4; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvCs22YO9kUvf1T_14worktree_mount22get_or_allocate_record(mut a0: *mut struct_16, mut a1: *mut struct_114, mut a2: *mut i64, mut a3: *mut i64, mut a4: *mut i64, mut a5: u64, mut a6: u64, mut a7: *mut u8, mut a8: *mut u64, mut a9: *mut i64) // return-dupe x4
{
  let mut v1: *mut i64; // stack - 0x1a0 | stack - 0x1b0 | stack - 0x500 | x21 | x24
  let mut v2: u8; // w8
  let mut v3: u64; // tmp
  let mut v4: i32; // tmp
  let mut v5: *mut i64; // stack + 0x0 | x24 | x26
  let mut v6: u64; // stack - 0x338 | x27
  let mut v7: [u8; 16]; // d0 | q0 | stack - 0x1c0 | stack - 0x340 | stack - 0x4a0 | x1 | x27
  let mut v8: [u8; 16]; // d0 | q0 | stack - 0x1b8 | stack - 0x1c0 | stack - 0x488 | stack - 0x498 | stack - 0x4d0 | stack - 0x4f0 | x0 | x1 | x20 | x25 | x26 | x27 | x9
  let mut v9: [u8; 16]; // q0 | stack - 0x1c0 | stack - 0x340 | x0 | x1 | x27 | x8
  let mut v10: i64; // stack - 0x488 | x0
  let mut v11: i64; // d0 | stack - 0x1f0 | x0
  let mut v12: [i64; 3]; // stack - 0x4f8 | stack - 0x78 | x25
  let mut v13: [u8; 24]; // stack - 0x4b8
  let mut v14: bool; // tmpzr | zr
  let mut v15: i64; // stack - 0x1c0 | stack - 0x340 | stack - 0x4f0 | tmp_ldxn | x0 | x1 | x25 | x26 | x8
  let mut v16: *mut (); // x0
  let mut v17: u64; // x0 | x27
  let mut v18: u64; // x1 | x24
  let mut v19: *mut i64; // x20 | x23
  let mut v20: *mut i64; // x23
  let mut v21: *mut i64; // x23
  let mut v22: i64; // stack - 0x1c0 | x0 | x25
  let mut v23: *mut (); // q0 | stack - 0x1b8 | stack - 0x498 | x27
  let mut v24: *mut i64; // stack - 0x1b0 | stack - 0x478 | stack - 0x490 | x28 | x8
  let mut v25: i64; // d0
  let mut v26: [u8; 16]; // x1:x0
  let mut v27: i64; // stack - 0x4f8 | x25
  let mut v28: *mut i64; // stack - 0x1b0 | stack - 0x330 | stack - 0x478 | stack - 0x490 | x28 | x8
  let mut v29: u64; // stack - 0x480
  let mut v30: *mut i64; // stack - 0x478 | x8
  let mut v31: u64; // d0 | stack - 0x458 | stack - 0x4a0
  let mut v32: u64; // q0 | stack - 0x450 | stack - 0x498
  let mut v33: *mut i64; // stack - 0x1b0 | stack - 0x448 | stack - 0x478 | stack - 0x490 | x28 | x8
  let mut v34: u64; // stack - 0x440
  let mut v35: u64; // stack - 0x438
  let mut v36: u64; // stack - 0x430
  let mut v37: i64; // d0 | stack - 0x428
  let mut v38: i64; // q0 | stack - 0x420
  let mut v39: i64; // stack - 0x418 | x9
  let mut v40: u64; // stack - 0x410
  let mut v41: u64; // d0 | stack - 0x3e0
  let mut v42: u64; // q0 | stack - 0x3d8
  let mut v43: u64; // stack - 0x3d0 | x10
  let mut v44: i64; // d0 | stack - 0x3c8
  let mut v45: i64; // q0 | stack - 0x3c0
  let mut v46: i64; // d1 | stack - 0x3b8
  let mut v47: i64; // q1 | stack - 0x3b0
  let mut v48: i64; // d0 | stack - 0x3a8
  let mut v49: i64; // q0 | stack - 0x3a0
  let mut v50: i64; // d1 | stack - 0x398
  let mut v51: i64; // q1 | stack - 0x390
  let mut v52: i64; // d0 | stack - 0x388
  let mut v53: i64; // q0 | stack - 0x380
  let mut v54: i64; // d1 | stack - 0x378
  let mut v55: i64; // q1 | stack - 0x370
  let mut v56: i64; // d0 | stack - 0x368
  let mut v57: i64; // q0 | stack - 0x360
  let mut v58: i64; // stack - 0x358 | x8
  let mut v59: i64; // d0 | stack - 0x350
  let mut v60: i64; // q0 | stack - 0x348
  let mut v61: *mut i64; // stack - 0x1b0 | stack - 0x330 | x2 | x8
  let mut v62: i64; // q0 | stack - 0x1e8 | x1
  let mut v63: [u8; 16]; // q1 | stack - 0x1e0
  let mut v64: [u8; 16]; // q0 | stack - 0x1d0
  let mut v65: *mut i64; // d1 | stack - 0x1b0 | stack - 0x478 | stack - 0x490 | stack - 0x500 | x10 | x21 | x28 | x8
  let mut v66: *mut *const (); // q1 | stack - 0x1a8
  let mut v67: [u8; 16]; // q0 | stack - 0x1a0
  let mut v68: [u8; 16]; // q1 | stack - 0x190
  let mut v69: *mut i64; // d0 | stack - 0x180 | stack - 0x4c0 | x10 | x11 | x3 | x9
  let mut v70: *mut *const (); // q0 | stack - 0x178
  let mut v71: *mut i64; // d1 | stack - 0x170 | x2 | x22
  let mut v72: *mut *const (); // q1 | stack - 0x168
  let mut v73: i64; // d0 | stack - 0x160
  let mut v74: i64; // q0 | stack - 0x158
  let mut v75: i64; // stack - 0x150 | x8
  
  v5 = a9;
  v15 = __RINvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB6_7HashMapNtCs22YO9kUvf1T_14worktree_mount14MountRecordKeyNtBQ_19WorktreeMountRecordINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE7get_mutBO_EBQ_();
  if v15 == 0 {
    if 0xfffffffffffffffe <= *a8 { // branch-flip
      if *a7 != 0x1 { // branch-flip
        v8._0_16_ = ZEXT816(1) << 0x40;
        v65 = core::ptr::null_mut__;
        v15 = __RNvMs5_NtCsbDOmPPY3Dh7_4path8rel_pathNtB5_10RelPathBuf14push_component(v8,a2[4] + 0x10,a2[5]);
        if v15 != 0 {
          /* kuna: unstructured goto to label_102f2e948 */ panic!("kuna: unstructured goto to label_102f2e948");
        }
        v9._0_16_ = v8._0_16_;
        v61 = v65;
      }
      else {
        v9._0_16_ = ZEXT816(1) << 0x40;
        v61 = core::ptr::null_mut__;
      }
      __RNvNtCs3D23YHuNlAj_7deltadb6client14safe_path_slug(v8,a5,a6);
      v17 = v8._8_8_ as u64;
      v15 = __RNvMs5_NtCsbDOmPPY3Dh7_4path8rel_pathNtB5_10RelPathBuf14push_component(v9,v8._8_8_,v65);
      if v15 != 0 {
        v10 = v15;
        v15 = __RNvNtCs8Mbv00yxnRz_4core6result13unwrap_failed(0x107e6a4b0,0x24,&mut v10,0x10967f9b0,0x10967f850);
// label_102f2e948:
        v9._0_8_ = v15;
        __RNvNtCs8Mbv00yxnRz_4core6result13unwrap_failed(_namespace_hash_is_a_valid_path_componentcalled__Result::unwrap____on_an__Err__valuemount_relative_path_has_no_repository_namean_existing_relative_path_component_remains_validinternal_error__entered_unreachable_code__replica_preparation_stops_a_stale_mount_slot_,0x28,v9,0x10967f9b0,0x10967f938);
// label_102f2e970:
        v22 = __RNvNtCs8Mbv00yxnRz_4core6option13expect_failed(_mount_relative_path_has_a_leaf_componentbumped_mount_name_is_a_valid_path_componentJujutsu_metadata_component_should_be_a_valid_relative_pathgit_common_dir_has_no_repository_parentnamespace_hash_is_a_valid_path_componentcalled__Result::unwrap____on_an__Err__valuemount_relative_path_has_no_repository_namean_existing_relative_path_component_remains_validinternal_error__entered_unreachable_code__replica_preparation_stops_a_stale_mount_slot_,0x28,0x10967f8d8);
        v8._0_8_ = v22; // return-dupe
        __RNvNtCs8Mbv00yxnRz_4core6result13unwrap_failed(_bumped_mount_name_is_a_valid_path_componentJujutsu_metadata_component_should_be_a_valid_relative_pathgit_common_dir_has_no_repository_parentnamespace_hash_is_a_valid_path_componentcalled__Result::unwrap____on_an__Err__valuemount_relative_path_has_no_repository_namean_existing_relative_path_component_remains_validinternal_error__entered_unreachable_code__replica_preparation_stops_a_stale_mount_slot_,0x2b,v8,0x10967f9b0,0x10967f8f0); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
      }
      if 1 <= v8._0_8_ {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v17,v8._0_8_,1);
      }
      v7._0_16_ = v9._0_16_;
      v28 = v61;
      __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(v8,v7);
      v15 = v8._0_8_;
      v17 = v8._8_8_ as u64;
      v22 = (*a1).field_0x18;
      if v22 != 0 { // branch-flip
        v1 = v65;
        v27 = 2;
        v23 = v7._8_8_ as *mut ();
        v24 = v28;
        loop {
          v19 = (*a1).field_0x0;
          v20 = &mut v19[1];
          v25 = *v19;
          v18 = CONCAT17(-(0 <= v25),CONCAT16(-(b'\0' <= (((v25 as u64) >> 0x30) as u8)),CONCAT15(-(b'\0' <= (((v25 as u64) >> 0x28) as u8)),CONCAT14(-(b'\0' <= (((v25 as u64) >> 0x20) as u8)),CONCAT13(-(b'\0' <= (((v25 as u64) >> 0x18) as u8)),CONCAT12(-(b'\0' <= (((v25 as u64) >> 0x10) as u8)),CONCAT11(-(b'\0' <= (((v25 as u64) >> 8) as u8)),-(b'\0' <= (v25 as u8))))))))) & 0x8080808080808080;
          loop {
            while v18 == 0 {
              v21 = &mut v20[1];
              v25 = *v20;
              v19 = &mut v19[-0x178];
              v18 = CONCAT17(-(0 <= v25),CONCAT16(-(b'\0' <= (((v25 as u64) >> 0x30) as u8)),CONCAT15(-(b'\0' <= (((v25 as u64) >> 0x28) as u8)),CONCAT14(-(b'\0' <= (((v25 as u64) >> 0x20) as u8)),CONCAT13(-(b'\0' <= (((v25 as u64) >> 0x18) as u8)),CONCAT12(-(b'\0' <= (((v25 as u64) >> 0x10) as u8)),CONCAT11(-(b'\0' <= (((v25 as u64) >> 8) as u8)),-(b'\0' <= (v25 as u8))))))))) & 0x8080808080808080;
              v20 = v21;
            }
            v3 = (v18 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v18 >> 7 & 0xff00ff00ff00ff) << 8;
            v3 = (v3 & 0xffff0000ffff0000) >> 0x10 | (v3 & 0xffff0000ffff) << 0x10;
            v4 = ((LZCOUNT(v3 >> 0x20 | v3 << 0x20) as u64) >> 3) as i32;
            if (v19[-v4 as i64 * 0x2f + -0x21] as *mut i64 == v24 && (v16 = v19[-v4 as i64 * 0x2f + -0x22] as *mut (), memcmp(v16,v23,v24 as u64) == 0)) {
              break;
            }
            v18 = v18 - 1 & v18;
            v22 -= 1;
            if v22 == 0 {
              /* kuna: unstructured goto to label_102f2e6e0 */ panic!("kuna: unstructured goto to label_102f2e6e0");
            }
          }
          v12[0] = v27;
          v26 = __RNvMNtCsbDOmPPY3Dh7_4path8rel_pathNtB2_7RelPath9file_name(v17,v1);
          if SUB168(v26,0) == 0 {
            /* kuna: unstructured goto to label_102f2e970 */ panic!("kuna: unstructured goto to label_102f2e970");
          }
          v11 = SUB168(v26,0);
          v62 = SUB168(v26,8);
          __RNvMNtCsbDOmPPY3Dh7_4path8rel_pathNtB2_7RelPath15to_rel_path_buf(&mut v10,v17,v1);
          __RNvMs5_NtCsbDOmPPY3Dh7_4path8rel_pathNtB5_10RelPathBuf3pop(&mut v10);
          v8._8_8_ = __RNvXs1i_NtCs8Mbv00yxnRz_4core3fmtReNtB6_7Display3fmtCs22YO9kUvf1T_14worktree_mount;
          v8._0_8_ = &mut v11 as i64;
          v65 = v12;
          v66 = __RNvXsd_NtNtNtCs8Mbv00yxnRz_4core3fmt3num3impyNtB9_7Display3fmt;
          __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(v9,0x109351afe,v8);
          v6 = v9._8_8_;
          v22 = __RNvMs5_NtCsbDOmPPY3Dh7_4path8rel_pathNtB5_10RelPathBuf14push_component(&mut v10,v9._8_8_,v61);
          if v22 != 0 {
            v8._0_8_ = v22;
            __RNvNtCs8Mbv00yxnRz_4core6result13unwrap_failed(_bumped_mount_name_is_a_valid_path_componentJujutsu_metadata_component_should_be_a_valid_relative_pathgit_common_dir_has_no_repository_parentnamespace_hash_is_a_valid_path_componentcalled__Result::unwrap____on_an__Err__valuemount_relative_path_has_no_repository_namean_existing_relative_path_component_remains_validinternal_error__entered_unreachable_code__replica_preparation_stops_a_stale_mount_slot_,0x2b,v8,0x10967f9b0,0x10967f8f0);
          }
          if v9._0_8_ != 0 {
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v6,v9._0_8_,1);
          }
          v8._8_8_ = v29 as *mut *const ();
          v8._0_8_ = v10;
          v65 = v30;
          if v7._0_8_ != 0 {
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v7._8_8_,v7._0_8_,1);
          }
          v7._0_16_ = v8._0_16_;
          v28 = v65;
          v27 += 1;
          v22 = (*a1).field_0x18;
          v23 = v8._8_8_;
          v24 = v65;
          if !(v22 != 0) {
            break;
          }
        }
// label_102f2e6e0:
      }
      else {
      }
    }
    else {
      __RNvCs22YO9kUvf1T_14worktree_mount27managed_mount_relative_path(v7,a8[1],a8[2],a5,a6);
      __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(v8,v7);
      v15 = v8._0_8_;
      v17 = v8._8_8_ as u64;
    }
    v31 = v7._0_8_;
    v32 = v7._8_8_;
    v58 = a3[0xe];
    v37 = *v5;
    v38 = v5[1];
    v39 = v5[2];
    v52 = a3[8];
    v53 = a3[9];
    v54 = a3[10];
    v55 = a3[0xb];
    v56 = a3[0xc];
    v57 = a3[0xd];
    v44 = *a3;
    v45 = a3[1];
    v46 = a3[2];
    v47 = a3[3];
    v48 = a3[4];
    v49 = a3[5];
    v50 = a3[6];
    v51 = a3[7];
    v43 = a8[2];
    v41 = *a8;
    v42 = a8[1];
    v33 = v28;
    v34 = 0;
    v35 = 1;
    v36 = 0;
    v59 = *a4;
    v60 = a4[1];
    v10 = 0;
    v40 = 0xffffffffffffffff;
    v11 = *a2;
    v62 = a2[1];
    v63._0_16_ = *(&mut a2[2] as *mut [u8; 16]);
    v64._0_16_ = *(&mut a2[4] as *mut [u8; 16]);
    __RNvXsF_Cs22YO9kUvf1T_14worktree_mountNtB5_19WorktreeMountRecordNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(v8,&mut v10);
    __RNvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB5_7HashMapNtCs22YO9kUvf1T_14worktree_mount14MountRecordKeyNtBP_19WorktreeMountRecordINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE6insertBP_(v9,a1,&mut v11,v8);
    if v9._0_8_ != 2 {
      __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCs22YO9kUvf1T_14worktree_mount19WorktreeMountRecordEBD_(v9);
    }
    memcpy(a0,&mut v10,0x148);
    if v15 == 0 {
      return;
    }
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v17,v15,1);
    return;
  }
  v1 = (v15 + 0xc0) as *mut i64;
  v2 = *((v15 + 200) as *mut u8);
  if v2 != 2 { // branch-flip
    if ((*((v15 + 0x108) as *mut i64) == a3[9] && *((v15 + 0x100) as *mut i64) == a3[8] && (*v1 == *a3)) && (v2 == *(&mut a3[1] as *mut u8))) {
      if v2 & 1 != 0 { // branch-flip
        v14 = *((v15 + 0xc9) as *mut i64) == *((a3 as i64 + 9) as *mut i64) && *((v15 + 0xd1) as *mut i64) == *((a3 as i64 + 0x11) as *mut i64);
      }
      else {
        v14 = 0;
        if *((v15 + 0xc9) as *mut i64) == *((a3 as i64 + 9) as *mut i64) && *((v15 + 0xd1) as *mut i64) == *((a3 as i64 + 0x11) as *mut i64) {
          v14 = *((v15 + 0xd9) as *mut i32) == *((a3 as i64 + 0x19) as *mut i32);
        }
      }
      if (v14 && (*((v15 + 0x140) as *mut i64) == a4[1] && *((v15 + 0x138) as *mut i64) == *a4)) {
        v69 = a3[8] as *mut i64;
        v70 = a3[9] as *mut *const ();
        v71 = a3[10] as *mut i64;
        v72 = a3[0xb] as *mut *const ();
        v73 = a3[0xc];
        v74 = a3[0xd];
        v75 = a3[0xe];
        v8._0_8_ = *a3;
        v8._8_8_ = a3[1] as *mut *const ();
        v65 = a3[2] as i64;
        v66 = a3[3] as *mut *const ();
        v67._0_16_ = *(&mut a3[4] as *mut [u8; 16]);
        v68._0_16_ = *(&mut a3[6] as *mut [u8; 16]);
        if 2 <= *((v15 + 0x130) as *mut u64) {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*((v15 + 0x110) as *mut u64),*((v15 + 0x130) as *mut u64) << 5,8);
        }
        (**((*((v15 + 0xe0) as *mut i64) + 0x20) as *mut *mut *const ()))(*((v15 + 0xf8) as *mut u64),*((v15 + 0xe8) as *mut u64),*((v15 + 0xf0) as *mut u64));
        /* kuna: unstructured goto to label_102f2e3f8 */ panic!("kuna: unstructured goto to label_102f2e3f8");
      }
    }
  }
  else if *((v15 + 0x140) as *mut i64) == a4[1] && *((v15 + 0x138) as *mut i64) == *a4 {
    v69 = a3[8] as *mut i64;
    v70 = a3[9] as *mut *const ();
    v71 = a3[10] as *mut i64;
    v72 = a3[0xb] as *mut *const ();
    v73 = a3[0xc];
    v74 = a3[0xd];
    v75 = a3[0xe];
    v8._0_8_ = *a3;
    v8._8_8_ = a3[1] as *mut *const ();
    v65 = a3[2] as i64;
    v66 = a3[3] as *mut *const ();
    v67._0_16_ = *(&mut a3[4] as *mut [u8; 16]);
    v68._0_16_ = *(&mut a3[6] as *mut [u8; 16]);
// label_102f2e3f8:
    *((v15 + 0x100) as *mut *mut i64) = v69;
    *((v15 + 0x108) as *mut *mut *const ()) = v70;
    *((v15 + 0x110) as *mut *mut i64) = v71;
    *((v15 + 0x118) as *mut *mut *const ()) = v72;
    *((v15 + 0x120) as *mut i64) = v73;
    *((v15 + 0x128) as *mut i64) = v74;
    *((v15 + 0x130) as *mut i64) = v75;
    *v1 = v8._0_8_;
    *((v15 + 200) as *mut *mut *const ()) = v8._8_8_;
    *((v15 + 0xd0) as *mut *mut i64) = v65;
    *((v15 + 0xd8) as *mut *mut *const ()) = v66;
    *((v15 + 0xe0) as *mut [u8; 16]) = v67._0_16_;
    *((v15 + 0xf0) as *mut [u8; 16]) = v68._0_16_;
    __RNvXsF_Cs22YO9kUvf1T_14worktree_mountNtB5_19WorktreeMountRecordNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(a0,v15);
    v15 = *v5;
    if (v15 != -1 && (v15 != 0)) {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v5[1],v15,1);
    }
    v18 = *a8;
    if (v18 <= 0xfffffffffffffffd && (v18 != 0)) {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(a8[1],v18,1);
    }
    v15 = *(a2[4] as *mut i64);
    *(a2[4] as *mut i64) = v15 + -1;
    LORelease();
    if v15 != 1 {
      return;
    }
    DataMemoryBarrier(2,1); // return-dupe
    __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcShE9drop_slowCs4AvsSZ4hCRs_14regex_automata(&mut a2[4]);
    return;
  }
  v8._0_8_ = v15 + 0x30;
  v65 = (v15 + 0x138) as i64;
  v8._8_8_ = __RNvXs4_NtCsbDOmPPY3Dh7_4path8rel_pathNtB5_10RelPathBufNtNtCs8Mbv00yxnRz_4core3fmt5Debug3fmt;
  v66 = __RNvXs8_NtCs3D23YHuNlAj_7deltadb5deltaNtB5_17LocalRepositoryIdNtNtCs8Mbv00yxnRz_4core3fmt5Debug3fmt;
  v67._8_8_ = __RNvXsR_NtCs8Mbv00yxnRz_4core6optionINtB5_6OptionINtNtCs3D23YHuNlAj_7deltadb4stub4StubNtNtBP_8worktree8WorktreeEENtNtB7_3fmt5Debug3fmtCs22YO9kUvf1T_14worktree_mount as u64;
  v67._0_8_ = v1 as u64;
  v68._8_8_ = __RNvXs3P_NtCs3D23YHuNlAj_7deltadb7historyNtB6_10WorktreeIdNtNtCs8Mbv00yxnRz_4core3fmt5Debug3fmt as u64;
  v68._0_8_ = a2 as u64;
  v70 = __RNvXs8_NtCs3D23YHuNlAj_7deltadb5deltaNtB5_17LocalRepositoryIdNtNtCs8Mbv00yxnRz_4core3fmt5Debug3fmt;
  v72 = __RNvXs0_NtCs3D23YHuNlAj_7deltadb4stubINtB5_4StubNtNtB7_8worktree8WorktreeENtNtCs8Mbv00yxnRz_4core3fmt5Debug3fmtCs22YO9kUvf1T_14worktree_mount;
  v69 = a4;
  v71 = a3;
  __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(v13,0x1093a2ea6,v8);
  v17 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error3msgNtNtCshxvaOLs88l5_5alloc6string6StringECs22YO9kUvf1T_14worktree_mount(v13);
  (*a0).field_0x0 = 2;
  (*a0).field_0x8 = v17;
  if 1 <= *v5 {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v5[1],*v5,1);
  }
  if 1 <= (*a8 as i64) {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(a8[1],*a8,1);
  }
  if 2 <= (a3[0xe] as u64) {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(a3[10],a3[0xe] << 5,8);
  }
  (**((a3[4] + 0x20) as *mut *mut *const ()))(a3[7],a3[5],a3[6]);
  v15 = *(a2[4] as *mut i64);
  *(a2[4] as *mut i64) = v15 + -1;
  LORelease();
  if v15 != 1 {
    return;
  }
  DataMemoryBarrier(2,1);
  __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcShE9drop_slowCs4AvsSZ4hCRs_14regex_automata(&mut a2[4]);
  return;
}
