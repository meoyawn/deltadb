// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: thread_view::selection_text_input_region
// Address: 0x1025fe1c4; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvCs8IpwkmZUuEM_11thread_view27selection_text_input_region(mut a0: *mut struct_118, mut a1: u64, mut a2: *mut struct_117, mut a3: u64) // return-dupe
{
  let mut v1: u64; // stack - 0x6da0 | x21 | x27 | x3 | x8
  let mut v2: u64; // stack - 0x6d98 | x1 | x20 | x21 | x27
  let mut v3: [u8; 16]; // d1 | q1 | stack - 0x6610 | stack - 0x6688 | stack - 0x6690 | x27
  let mut v4: [u8; 16]; // d0 | q0 | stack - 0x65b0 | stack - 0x65b4 | stack - 0x65b8 | stack - 0xb0 | w8 | x19 | x22 | x8 | x9
  let mut v5: u32; // stack - 0x3380 | stack - 0x65a0 | w8
  let mut v6: u64; // x2
  let mut v7: [u8; 1104]; // stack - 0x6d90
  let mut v8: u64; // stack - 0x65b4 | stack - 0x65b8 | w8
  let mut v9: i64; // stack - 0x68b8 | x8
  let mut v10: i64; // d0 | stack - 0x6640 | stack - 0x66c0 | stack - 0x6dd0 | x24
  let mut v11: u64; // d0 | stack - 0x6590 | stack - 0x6940 | w8
  let mut v12: u64; // stack - 0x6d98 | x1 | x20 | x21 | x27 | x9
  let mut v13: [u8; 128]; // stack - 0x3368
  let mut v14: u32; // stack - 0x65a0 | w8
  let mut v15: u32; // stack - 0x3380 | w8
  let mut v16: u64; // q0 | stack - 0x6588
  let mut v17: [i64; 77]; // stack - 0x6508
  let mut v18: [u64; 72]; // stack - 0x62a0
  let mut v19: [i64; 77]; // stack - 0x32e8
  let mut v20: [u64; 1505]; // stack - 0x3080
  let mut v21: i64; // d0 | stack - 0x128 | stack - 0xa8 | stack - 0xe0 | tmp_ldxn | x19 | x8
  let mut v22: u64; // stack - 0x100 | stack - 0x65a8 | stack - 0x80 | stack - 0xa0 | x0 | x10 | x2 | x21 | x25 | x8
  let mut v23: i64; // stack - 0x6640 | stack - 0x6890 | stack - 0x6dd0 | x0 | x20 | x21 | x24 | x8
  let mut v24: u64; // q0 | stack - 0x100 | stack - 0x120 | stack - 0x6510 | stack - 0x65a8 | stack - 0x6610 | stack - 0x6d98 | stack - 0x80 | stack - 0xa0 | stack - 0xa8 | stack - 0xd8 | x0 | x1 | x19 | x2 | x20 | x21 | x25 | x26 | x27 | x8 | x9
  let mut v25: u64; // stack - 0x6510 | x19
  let mut v26: *mut u64; // x19 | x20
  let mut v27: u64; // stack - 0x100 | stack - 0x130 | stack - 0x65a8 | stack - 0x80 | stack - 0xa0 | stack - 0xb0 | x0 | x10 | x2 | x21 | x22 | x25 | x26 | x8
  let mut v28: u64; // stack - 0x108 | stack - 0x88 | x25
  let mut v29: u64; // stack - 0x100 | stack - 0x130 | stack - 0x6610 | stack - 0x80 | stack - 0xb0 | x21 | x22 | x27 | x8
  let mut v30: u64; // d1 | stack - 0x118 | stack - 0x98 | stack - 0xd0 | x27
  let mut v31: u64; // q1 | stack - 0x110 | stack - 0x90 | stack - 0xc8 | x28
  let mut v32: [u8; 16]; // x1:x0
  let mut v33: i64; // stack - 0x6630 | stack - 0x6dc0 | x1 | x23 | x8
  let mut v34: i64; // stack - 0x6628 | stack - 0x6db8 | x2 | x22 | x8
  let mut v35: i64; // stack - 0x6638 | stack - 0x6db0 | x8 | x9
  let mut v36: u64; // stack - 0x6620 | stack - 0x6da8 | x0 | x8
  let mut v37: u64; // q0 | stack - 0x6588 | stack - 0x6938
  let mut v38: u64; // d1 | stack - 0x6580 | stack - 0x6930
  let mut v39: u64; // q1 | stack - 0x6578 | stack - 0x6928
  let mut v40: [u8; 16]; // q0 | stack - 0x6570 | stack - 0x6920
  let mut v41: u64; // d1 | stack - 0x6560 | stack - 0x6910
  let mut v42: u64; // q1 | stack - 0x6558 | stack - 0x6908
  let mut v43: u64; // d0 | stack - 0x6550 | stack - 0x6900
  let mut v44: u64; // q0 | stack - 0x6548 | stack - 0x68f8
  let mut v45: u64; // d1 | stack - 0x6540 | stack - 0x68f0
  let mut v46: u64; // q1 | stack - 0x6538 | stack - 0x68e8
  let mut v47: u64; // d0 | stack - 0x6530 | stack - 0x68e0
  let mut v48: u64; // q0 | stack - 0x6528 | stack - 0x68d8
  let mut v49: u64; // d1 | stack - 0x6520 | stack - 0x68d0
  let mut v50: u64; // q1 | stack - 0x6518 | stack - 0x68c8
  let mut v51: u64; // stack - 0x6510 | stack - 0x68c0 | x19
  let mut v52: u64; // stack - 0x68b0
  let mut v53: i64; // stack - 0x68a0 | x8
  let mut v54: i64; // stack - 0x6898 | x0 | x19 | x8
  let mut v55: i64; // stack - 0x6890 | x20 | x21
  let mut v56: i64; // d0 | stack - 0x66c0
  let mut v57: i64; // q0 | stack - 0x66b8
  let mut v58: i64; // d1 | stack - 0x66b0
  let mut v59: i64; // q1 | stack - 0x66a8
  let mut v60: [u8; 16]; // q0 | stack - 0x66a0
  let mut v61: i64; // d1 | stack - 0x6690
  let mut v62: i64; // q1 | stack - 0x6688
  let mut v63: i64; // d0 | stack - 0x6680
  let mut v64: i64; // q0 | stack - 0x6678
  let mut v65: i64; // d1 | stack - 0x6670
  let mut v66: i64; // q1 | stack - 0x6668
  let mut v67: i64; // d0 | stack - 0x6660
  let mut v68: i64; // q0 | stack - 0x6658
  let mut v69: i64; // d1 | stack - 0x6650
  let mut v70: i64; // q1 | stack - 0x6648
  let mut v71: i64; // q0 | stack - 0x6638 | stack - 0x66b8 | stack - 0x6db0 | x9
  let mut v72: i64; // d1 | stack - 0x6630 | stack - 0x66b0 | stack - 0x6dc0 | x8
  let mut v73: i64; // q1 | stack - 0x6628 | stack - 0x66a8 | stack - 0x6db8 | x8
  let mut v74: [u8; 16]; // q0 | stack - 0x6620 | stack - 0x66a0 | stack - 0x6da8 | x8
  let mut v75: i64; // d0 | stack - 0x6600 | stack - 0x6680
  let mut v76: i64; // q0 | stack - 0x65f8 | stack - 0x6678
  let mut v77: i64; // d1 | stack - 0x65f0 | stack - 0x6670
  let mut v78: i64; // q1 | stack - 0x65e8 | stack - 0x6668
  let mut v79: i64; // d0 | stack - 0x65e0 | stack - 0x6660
  let mut v80: i64; // q0 | stack - 0x65d8 | stack - 0x6658
  let mut v81: i64; // d1 | stack - 0x65d0 | stack - 0x6650
  let mut v82: i64; // q1 | stack - 0x65c8 | stack - 0x6648
  let mut v83: i64; // stack - 0x65b0 | x8
  let mut v84: u64; // stack - 0x6510 | stack - 0x65a8 | x19 | x8 | x9
  let mut v85: u32; // stack - 0x659c
  let mut v86: u64; // stack - 0x6598
  let mut v87: u64; // d0 | stack - 0x6590
  let mut v88: u64; // d1 | stack - 0x6580
  let mut v89: u64; // q1 | stack - 0x6578
  let mut v90: [u8; 16]; // q0 | stack - 0x6570
  let mut v91: u64; // d1 | stack - 0x6560
  let mut v92: u64; // q1 | stack - 0x6558
  let mut v93: u64; // d0 | stack - 0x6550
  let mut v94: u64; // q0 | stack - 0x6548
  let mut v95: u64; // d1 | stack - 0x6540
  let mut v96: u64; // q1 | stack - 0x6538
  let mut v97: u64; // d0 | stack - 0x6530
  let mut v98: u64; // q0 | stack - 0x6528
  let mut v99: u64; // d1 | stack - 0x6520
  let mut v100: u64; // q1 | stack - 0x6518
  let mut v101: u64; // stack - 0x6510 | x19
  let mut v102: u64; // stack - 0x6060
  let mut v103: u64; // stack - 0x3398 | x8
  let mut v104: i64; // stack - 0x3390 | x8
  let mut v105: u64; // stack - 0x3388
  let mut v106: u32; // stack - 0x337c
  let mut v107: u64; // stack - 0x3378
  let mut v108: u64; // stack - 0x178 | x8
  let mut v109: i64; // stack - 0x170 | x8
  let mut v110: u64; // stack - 0x168
  let mut v111: u64; // stack - 0x160
  let mut v112: u64; // stack - 0x158
  let mut v113: u64; // stack - 0x130 | stack - 0xb0 | x22 | x8
  let mut v114: i64; // d0 | stack - 0x128 | stack - 0xa8 | stack - 0xe0 | x19 | x8
  let mut v115: u64; // q0 | stack - 0x120 | stack - 0xa0 | stack - 0xd8 | x26
  let mut v116: u64; // d1 | stack - 0x118 | stack - 0x98 | stack - 0xd0 | x27
  let mut v117: u64; // q1 | stack - 0x110 | stack - 0x90 | stack - 0xc8 | x28
  let mut v118: [u8; 16]; // d0 | q0 | stack - 0x108 | stack - 0x80 | stack - 0x88 | stack - 0xb8 | stack - 0xc0 | x21 | x25
  let mut v119: *mut u64; // stack - 0xf0 | x8
  let mut v120: u8; // stack - 0xe8
  let mut v121: i64; // d0 | stack - 0xa8 | stack - 0xe0
  let mut v122: u64; // q0 | stack - 0xa0 | stack - 0xd8
  let mut v123: u64; // d1 | stack - 0x98 | stack - 0xd0
  let mut v124: u64; // q1 | stack - 0x90 | stack - 0xc8
  let mut v125: u64; // d0 | stack - 0x88 | stack - 0xc0
  let mut v126: u64; // q0 | stack - 0x80 | stack - 0xb8
  let mut v127: u64; // q0 | stack - 0x65a8 | stack - 0xa0 | x10 | x26 | x8
  let mut v128: u64; // d1 | stack - 0x98 | x27
  let mut v129: u64; // q1 | stack - 0x90 | x28
  let mut v130: u64; // d0 | stack - 0x88 | x25
  let mut v131: u64; // q0 | stack - 0x80 | x21
  
  v102 = 0;
  if (*a2).field_0x0 != 0x3 || (*a2).field_0x28 != 0x3 {
    (*a0).field_0x0 = 0x1b;
    return;
  }
  v27 = (*a2).field_0x30;
  v29 = (*a2).field_0x8;
  v1 = v27;
  if v29 <= v27 {
    v1 = v29;
  }
  v2 = v27;
  if v27 <= v29 {
    v2 = v29;
  }
  v12 = v2;
  __RNvMsF_Csd3o7nXBhynO_6threadNtB5_6Thread19transcript_snapshot(v7);
  v22 = __RNvMsB_NtCs3D23YHuNlAj_7deltadb6clientNtB5_14BufferSnapshot3len(v7);
  __RNvMsb_NtCsd3o7nXBhynO_6thread16transcript_indexNtB5_14ThreadSnapshot22raw_last_turn_boundary(&mut v8,v7);
  v23 = CONCAT44(v8._4_4_,v8 as i32);
  if v23 != -1 { // branch-flip
    if v23 != 0 {
      if v23 != 1 {
        (**((v83 + 0x20) as *mut *mut *const ()))(v86,v84,CONCAT44(v85,v14));
      }
      /* kuna: unstructured goto to label_1025fe294 */ panic!("kuna: unstructured goto to label_1025fe294");
    }
    v43 = v93;
    v44 = v94;
    v45 = v95;
    v46 = v96;
    v47 = v97;
    v48 = v98;
    v49 = v99;
    v50 = v100;
    v11 = v87;
    v37 = v16;
    v38 = v88;
    v39 = v89;
    v40._0_16_ = v90._0_16_;
    v41 = v91;
    v42 = v92;
    v51 = v101;
    v25 = v101;
  }
  else {
// label_1025fe294:
    v11 = CONCAT71(v11._1_7_,0xff);
  }
  __RNvMs8_NtCsd3o7nXBhynO_6thread16transcript_indexNtB5_14ThreadSnapshot18trailing_draft_run(&mut v9,v7);
  v23 = __RNvNtCs5yj3heXl1W2_12delta_common9chat_mode14composer_draft(&mut v9,a1,a3);
  v24 = __RNvNtCs5yj3heXl1W2_12delta_common13feature_flags17chat_mode_enabled(a3);
  if (((v23 != 0 && (v24 & 1 != 0)) && (v24 = *((v23 + 0x100) as *mut u64), v24 <= v1)) && (v6 = *((v23 + 0x108) as *mut u64), v2 <= *((v23 + 0x108) as *mut u64))) {
// label_1025fe390:
    v22 = v6;
// label_1025fe8b4:
    v32 = __RNvMs9_NtCsd3o7nXBhynO_6thread16transcript_indexNtB5_14ThreadSnapshot33region_clamped_to_embedded_blocks(v7,v24,v22,v1,v2);
    (*a0).field_0x8 = SUB168(v32,0);
    (*a0).field_0x10 = SUB168(v32,8);
    (*a0).field_0x0 = 0x1c;
// label_1025fe8c8:
    if v9 != 0 {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v52,v9 << 7,8);
    }
    if v55 != 0 {
      v26 = (v54 + 0x110) as *mut u64;
      v23 = v55;
      loop {
        v21 = *(*v26 as *mut i64);
        *(*v26 as *mut i64) = v21 + -1;
        LORelease();
        if v21 == 1 {
          DataMemoryBarrier(2,1);
          __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcSNtNtCs3D23YHuNlAj_7deltadb5delta7ActorIdE9drop_slowCsd3o7nXBhynO_6thread(v26);
        }
        v26 = &mut v26[0x27];
        v23 -= 1;
        if !(v23 != 0) {
          break;
        }
      }
    }
    if v53 == 0 {
      __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsd3o7nXBhynO_6thread16transcript_index14ThreadSnapshotECs8IpwkmZUuEM_11thread_view(v7); // return-dupe
      return;
    }
  }
  else {
    if v2 == v22 {
      if v23 != 0 {
// label_1025fe38c:
        v24 = *((v23 + 0x100) as *mut u64);
        v6 = *((v23 + 0x108) as *mut u64);
        /* kuna: unstructured goto to label_1025fe390 */ panic!("kuna: unstructured goto to label_1025fe390");
      }
      if v27 != v29 {
// label_1025fe360:
        v24 = v2;
        if v11 as u8 != 0xff {
          /* kuna: unstructured goto to label_1025fe410 */ panic!("kuna: unstructured goto to label_1025fe410");
        }
        /* kuna: unstructured goto to label_1025fe8b4 */ panic!("kuna: unstructured goto to label_1025fe8b4");
      }
      __RNvMsF_Csd3o7nXBhynO_6threadNtB5_6Thread8actor_id(&mut v8,a1);
      if __RNvMsF_Csd3o7nXBhynO_6threadNtB5_6Thread29has_active_composer_for_actor(a1,&mut v8) & 1 != 0 {
        /* kuna: unstructured goto to label_1025fe360 */ panic!("kuna: unstructured goto to label_1025fe360");
      }
      v32 = __RNvMs8_NtCsd3o7nXBhynO_6thread16transcript_indexNtB5_14ThreadSnapshot35next_composer_draft_opening_storage(v7);
      __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(a0,SUB168(v32,0),SUB168(v32,8));
      /* kuna: unstructured goto to label_1025fe8c8 */ panic!("kuna: unstructured goto to label_1025fe8c8");
    }
    if (v11 as u8 != 0xff && (v25 <= v2)) {
      if v23 != 0 {
        /* kuna: unstructured goto to label_1025fe38c */ panic!("kuna: unstructured goto to label_1025fe38c");
      }
// label_1025fe410:
      __RNvMs9_NtCsd3o7nXBhynO_6thread16transcript_indexNtB5_14ThreadSnapshot28comment_summary_header_range(&mut v8,v7,&mut v11);
      if v8 as i32 == 0 {
        v84 = v25;
      }
      v24 = v22;
      if v84 <= v22 {
        v24 = v84;
      }
      /* kuna: unstructured goto to label_1025fe8b4 */ panic!("kuna: unstructured goto to label_1025fe8b4");
    }
    __RNvMs8_NtCsd3o7nXBhynO_6thread16transcript_indexNtB5_14ThreadSnapshot31turn_boundaries_rev_from_offset(&mut v8,v7,v1);
    __RNCNvMs8_NtCsd3o7nXBhynO_6thread16transcript_indexNtB7_14ThreadSnapshot31turn_boundaries_rev_from_offset0Cs8IpwkmZUuEM_11thread_view(&mut v10,&mut v8);
    v5 = v14;
    v23 = v10;
    if v10 != -1 {
      v63 = *((v74._8_8_ + 0x40) as *mut i64);
      v64 = *((v74._8_8_ + 0x48) as *mut i64);
      v65 = *((v74._8_8_ + 0x50) as *mut i64);
      v66 = *((v74._8_8_ + 0x58) as *mut i64);
      v67 = *((v74._8_8_ + 0x60) as *mut i64);
      v68 = *((v74._8_8_ + 0x68) as *mut i64);
      v69 = *((v74._8_8_ + 0x70) as *mut i64);
      v70 = *((v74._8_8_ + 0x78) as *mut i64);
      v56 = *(v74._8_8_ as *mut i64);
      v57 = *((v74._8_8_ + 8) as *mut i64);
      v58 = *((v74._8_8_ + 0x10) as *mut i64);
      v59 = *((v74._8_8_ + 0x18) as *mut i64);
      v60._0_16_ = *((v74._8_8_ + 0x20) as *mut [u8; 16]);
      v61 = *((v74._8_8_ + 0x30) as *mut i64);
      v62 = *((v74._8_8_ + 0x38) as *mut i64);
      v29 = v3._0_8_;
      v36 = v74._0_8_;
      v35 = v71;
      v34 = v73;
      v33 = v72;
    }
    if v14 != 0 {
      v21 = 0;
      v14 = 0;
      loop {
        if *((&mut v16 as i64 + v21) as *mut u8) != 0xff {
          (**((*((v17 as i64 + v21) as *mut i64) + 0x20) as *mut *mut *const ()))(*((v17 as i64 + v21 + 0x18) as *mut u64),*((v17 as i64 + v21 + 8) as *mut u64),*((v17 as i64 + v21 + 0x10) as *mut u64));
        }
        if *((v18 as i64 + v21) as *mut u64) != 0xffffffffffffffff && 2 <= *((v18 as i64 + v21) as *mut u64) {
          (**((*((v18 as i64 + v21 + 8) as *mut i64) + 0x20) as *mut *mut *const ()))(*((v18 as i64 + v21 + 0x20) as *mut u64),*((v18 as i64 + v21 + 0x10) as *mut u64),*((v18 as i64 + v21 + 0x18) as *mut u64));
        }
        v21 += 800;
        if !(v5 as u64 * 800 - v21 != 0) {
          break;
        }
      }
    }
    if v103 != 0xffffffffffffffff && 2 <= v103 { // branch-flip
      (**((v104 + 0x20) as *mut *mut *const ()))(v107,v105,CONCAT44(v106,v15));
      if v23 == -1 {
        /* kuna: unstructured goto to label_1025fe634 */ panic!("kuna: unstructured goto to label_1025fe634");
      }
    }
    else if v23 == -1 {
// label_1025fe634:
      v24 = 0;
      /* kuna: unstructured goto to label_1025fe8b4 */ panic!("kuna: unstructured goto to label_1025fe8b4");
    }
    v75 = v63;
    v76 = v64;
    v77 = v65;
    v78 = v66;
    v79 = v67;
    v80 = v68;
    v81 = v69;
    v82 = v70;
    v10 = v56;
    v71 = v57;
    v72 = v58;
    v73 = v59;
    v3._8_8_ = v62;
    v3._0_8_ = v61;
    v74._0_16_ = v60._0_16_;
    if v23 == 0 {
      __RNvMs9_NtCsd3o7nXBhynO_6thread16transcript_indexNtB5_14ThreadSnapshot21message_content_range(&mut v8,v7,&mut v10);
      if CONCAT44(v8._4_4_,v8 as i32) != 1 { // branch-flip
        __RNvMs9_NtCsd3o7nXBhynO_6thread16transcript_indexNtB5_14ThreadSnapshot10turn_range(v4,v7,&mut v10);
      }
      else {
        v4._4_4_ = v8._4_4_;
        v4._0_4_ = v8 as i32;
        v4._8_8_ = v83;
        v127 = v84;
      }
      v27 = v127;
      v24 = v4._8_8_;
      if v4._0_4_ & 1 == 0 {
        v27 = v22;
        v24 = v29;
      }
      v22 = v27;
      /* kuna: unstructured goto to label_1025fe8b4 */ panic!("kuna: unstructured goto to label_1025fe8b4");
    }
    __RNvMs8_NtCsd3o7nXBhynO_6thread16transcript_indexNtB5_14ThreadSnapshot24turns_starting_at_offset(&mut v8,v7,v1);
    v120 = 0;
    v119 = &mut v12;
// label_1025fe538:
    v29 = v113;
    v113 = 0xfffffffffffffffe;
    if v29 != 0xfffffffffffffffe { // branch-flip
      if v29 == 0xffffffffffffffff {
        /* kuna: unstructured goto to label_1025fe6b8 */ panic!("kuna: unstructured goto to label_1025fe6b8");
      }
      v21 = v114;
      v22 = v118._8_8_;
      v28 = v118._0_8_;
      v24 = v115;
      v30 = v116;
      v31 = v117;
// label_1025fe5a0:
      __RINvYINtNtNtNtCs8Mbv00yxnRz_4core4iter7sources7from_fn6FromFnNCINvMs8_NtCsd3o7nXBhynO_6thread16transcript_indexNtB16_14ThreadSnapshot44effective_transcript_boundaries_from_cursorsNtB16_10SeekPrefixE0ENtNtNtBa_6traits8iterator8Iterator8try_folduNCINvNvB3c_8find_map5checkTRNtNtCs3D23YHuNlAj_7deltadb13buffer_anchor12BufferAnchorNtNtB18_15message_segment21TranscriptSegmentKindjETB4l_NtB18_4RolejEQNCNvB12_27turn_boundaries_from_offset0E0INtNtNtBc_3ops12control_flow11ControlFlowB63_EECs8IpwkmZUuEM_11thread_view(v4,&mut v8);
      if v4._0_8_ != 0xffffffffffffffff {
        v121 = v4._8_8_;
        v122 = v127;
        v123 = v128;
        v124 = v129;
        v125 = v130;
        v126 = v131;
      }
      v113 = v4._0_8_;
      v114 = v121;
      v115 = v122;
      v116 = v123;
      v117 = v124;
      v118._8_8_ = v126;
      v118._0_8_ = v125;
      v27 = v4._0_8_;
    }
    else {
      __RINvYINtNtNtNtCs8Mbv00yxnRz_4core4iter7sources7from_fn6FromFnNCINvMs8_NtCsd3o7nXBhynO_6thread16transcript_indexNtB16_14ThreadSnapshot44effective_transcript_boundaries_from_cursorsNtB16_10SeekPrefixE0ENtNtNtBa_6traits8iterator8Iterator8try_folduNCINvNvB3c_8find_map5checkTRNtNtCs3D23YHuNlAj_7deltadb13buffer_anchor12BufferAnchorNtNtB18_15message_segment21TranscriptSegmentKindjETB4l_NtB18_4RolejEQNCNvB12_27turn_boundaries_from_offset0E0INtNtNtBc_3ops12control_flow11ControlFlowB63_EECs8IpwkmZUuEM_11thread_view(v4,&mut v8);
      if v4._0_8_ == 0xffffffffffffffff {
        /* kuna: unstructured goto to label_1025fe6b8 */ panic!("kuna: unstructured goto to label_1025fe6b8");
      }
      v27 = v113;
      v21 = v4._8_8_;
      v22 = v131;
      v29 = v4._0_8_;
      v28 = v130;
      v24 = v127;
      v30 = v128;
      v31 = v129;
      if v113 == 0xfffffffffffffffe {
        /* kuna: unstructured goto to label_1025fe5a0 */ panic!("kuna: unstructured goto to label_1025fe5a0");
      }
    }
    if v22 < v12 {
      if v29 == 1 {
        /* kuna: unstructured goto to label_1025fe538 */ panic!("kuna: unstructured goto to label_1025fe538");
      }
      if v29 == 0 {
        v21 = 0x64c0;
        if v27 != 0xffffffffffffffff {
          v21 = 0x64b8;
        }
        v29 = v22;
        if v22 <= *((&mut v8 as i64 + v21) as *mut u64) {
          v29 = *((&mut v8 as i64 + v21) as *mut u64);
        }
        __RNvMs9_NtCsd3o7nXBhynO_6thread16transcript_indexNtB5_14ThreadSnapshot21message_content_range(v4,v7,v28);
        v27 = v127;
        v24 = v4._8_8_;
        if v4._0_4_ == 0 {
          v27 = v29;
          v24 = v22;
        }
        __RNvXNtCsaXgZSdqfaJg_8arrayvec8arrayvecINtB2_8ArrayVecINtNtCs2EvyNBZUBuT_17delta_collections5btree11CursorFrameINtNtNtCs3D23YHuNlAj_7deltadb6client3map15OrderedMapEntryNtNtB1R_13buffer_anchor12BufferAnchorNtNtCsd3o7nXBhynO_6thread15message_segment14MessageSegmentNtNtB3k_16transcript_index17TranscriptSummaryENtB4e_10SeekPrefixNtNtBU_9allocator11RcAllocatorEKj10_ENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCs8IpwkmZUuEM_11thread_view(&mut v14);
        if (v108 != 0xffffffffffffffff && (2 <= v108)) {
          (**((v109 + 0x20) as *mut *mut *const ()))(v112,v110,v111);
        }
        __RNvXNtCsaXgZSdqfaJg_8arrayvec8arrayvecINtB2_8ArrayVecINtNtCs2EvyNBZUBuT_17delta_collections5btree11CursorFrameINtNtNtCs3D23YHuNlAj_7deltadb6client3map15OrderedMapEntryNtNtB1R_13buffer_anchor12BufferAnchorNtNtCsd3o7nXBhynO_6thread15message_segment14MessageSegmentNtNtB3k_16transcript_index17TranscriptSummaryENtB4e_10SeekPrefixNtNtBU_9allocator11RcAllocatorEKj10_ENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCs8IpwkmZUuEM_11thread_view(&mut v15);
        if ((v113 != 0xfffffffffffffffe && (v113 != 0xffffffffffffffff)) && (2 <= v113)) {
          (**((v114 + 0x20) as *mut *mut *const ()))(v117,v115,v116,v1);
        }
        v32 = __RNvMs9_NtCsd3o7nXBhynO_6thread16transcript_indexNtB5_14ThreadSnapshot33region_clamped_to_embedded_blocks(v7,v24,v27,v1,v2);
        (*a0).field_0x8 = SUB168(v32,0);
        (*a0).field_0x10 = SUB168(v32,8);
        (*a0).field_0x0 = 0x1c;
        if v23 != 1 {
          (**((v35 + 0x20) as *mut *mut *const ()))(v36,v33,v34);
        }
        /* kuna: unstructured goto to label_1025fe8c8 */ panic!("kuna: unstructured goto to label_1025fe8c8");
      }
      (**((v21 + 0x20) as *mut *mut *const ()))(v31,v24,v30);
      /* kuna: unstructured goto to label_1025fe538 */ panic!("kuna: unstructured goto to label_1025fe538");
    }
    v120 = 1;
    if 2 <= v29 {
      (**((v21 + 0x20) as *mut *mut *const ()))(v31,v24,v30);
    }
// label_1025fe6b8:
    v5 = v14;
    if v14 != 0 {
      v21 = 0;
      v14 = 0;
      loop {
        if *((&mut v16 as i64 + v21) as *mut u8) != 0xff {
          (**((*((v17 as i64 + v21) as *mut i64) + 0x20) as *mut *mut *const ()))(*((v17 as i64 + v21 + 0x18) as *mut u64),*((v17 as i64 + v21 + 8) as *mut u64),*((v17 as i64 + v21 + 0x10) as *mut u64));
        }
        if *((v18 as i64 + v21) as *mut u64) != 0xffffffffffffffff && 2 <= *((v18 as i64 + v21) as *mut u64) {
          (**((*((v18 as i64 + v21 + 8) as *mut i64) + 0x20) as *mut *mut *const ()))(*((v18 as i64 + v21 + 0x20) as *mut u64),*((v18 as i64 + v21 + 0x10) as *mut u64),*((v18 as i64 + v21 + 0x18) as *mut u64));
        }
        v21 += 800;
        if !(v5 as u64 * 800 - v21 != 0) {
          break;
        }
      }
    }
    if v108 != 0xffffffffffffffff && 2 <= v108 {
      (**((v109 + 0x20) as *mut *mut *const ()))(v112,v110,v111);
    }
    v5 = v15;
    if v15 != 0 {
      v21 = 0;
      v15 = 0;
      loop {
        if v13[v21] != 0xff {
          (**((*((v19 as i64 + v21) as *mut i64) + 0x20) as *mut *mut *const ()))(*((v19 as i64 + v21 + 0x18) as *mut u64),*((v19 as i64 + v21 + 8) as *mut u64),*((v19 as i64 + v21 + 0x10) as *mut u64));
        }
        if *((v20 as i64 + v21) as *mut u64) != 0xffffffffffffffff && 2 <= *((v20 as i64 + v21) as *mut u64) {
          (**((*((v20 as i64 + v21 + 8) as *mut i64) + 0x20) as *mut *mut *const ()))(*((v20 as i64 + v21 + 0x20) as *mut u64),*((v20 as i64 + v21 + 0x10) as *mut u64),*((v20 as i64 + v21 + 0x18) as *mut u64));
        }
        v21 += 800;
        if !(v5 as u64 * 800 - v21 != 0) {
          break;
        }
      }
    }
    if 0xfffffffffffffffe <= v113 || v113 <= 1 { // branch-flip
      (*a0).field_0x0 = 0x1a;
    }
    else {
      (**((v114 + 0x20) as *mut *mut *const ()))(v117,v115,v116);
      (*a0).field_0x0 = 0x1a;
    }
    if v23 != 1 {
      (**((v35 + 0x20) as *mut *mut *const ()))(v36,v33,v34);
    }
    if v9 != 0 {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v52,v9 << 7,8);
    }
    if v55 != 0 {
      v26 = (v54 + 0x110) as *mut u64;
      v23 = v55;
      loop {
        v21 = *(*v26 as *mut i64);
        *(*v26 as *mut i64) = v21 + -1;
        LORelease();
        if v21 == 1 {
          DataMemoryBarrier(2,1);
          __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcSNtNtCs3D23YHuNlAj_7deltadb5delta7ActorIdE9drop_slowCsd3o7nXBhynO_6thread(v26);
        }
        v26 = &mut v26[0x27];
        v23 -= 1;
        if !(v23 != 0) {
          break;
        }
      }
    }
    if v53 == 0 {
      __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsd3o7nXBhynO_6thread16transcript_index14ThreadSnapshotECs8IpwkmZUuEM_11thread_view(v7);
      return;
    }
  }
  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v54,v53 * 0x138,8);
  __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsd3o7nXBhynO_6thread16transcript_index14ThreadSnapshotECs8IpwkmZUuEM_11thread_view(v7);
  return;
}
