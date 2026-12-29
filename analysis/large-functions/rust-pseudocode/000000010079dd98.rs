// Kuna 1.906 unsafe Rust pseudocode, not original or necessarily buildable source.
// Binary SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// Address: 0x10079dd98
// Symbol: __RNvMs_NtCs8hsSsqM5tuH_9delta_app14feedback_modalNtB4_13FeedbackModal6submit
// Demangled: <delta_app::feedback_modal::FeedbackModal>::submit

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMs_NtCs8hsSsqM5tuH_9delta_app14feedback_modalNtB4_13FeedbackModal6submit(mut a0: *mut (), mut a1: i64, mut a2: *mut i64) // return-dupe
{
  let mut v1: u64; // x12 | x9
  let mut v2: u32; // w23
  let mut v3: u32; // w24
  let mut v4: u32; // w23
  let mut v5: [u8; 16]; // q0 | ram 0x107780e0d | ram 0x107780e0f
  let mut v6: [u8; 16]; // q0 | x1:x0
  let mut v7: [u8; 16]; // d0 | q0 | stack - 0x280 | stack - 0x524 | stack - 0x528
  let mut v8: [u8; 16]; // q0 | stack - 0x25e | stack - 0x25f | stack - 0x260 | stack - 0x408
  let mut v9: [u8; 16]; // d0 | q0 | stack - 0x18c | stack - 0x190 | stack - 0x350
  let mut v10: [u8; 16]; // q1 | stack - 0x174 | stack - 0x178 | stack - 0x4b0 | x8
  let mut v11: u64; // stack - 0x468 | stack - 0x730 | x8 | x9
  let mut v12: u64; // stack - 0x480 | stack - 0x748 | x8 | x9
  let mut v13: *mut *mut u32; // d0 | stack - 0x710 | x10 | x20 | x24 | x25 | x26 | x27 | x28 | x8
  let mut v14: [i64; 3]; // stack - 0x5a8 | x9
  let mut v15: [u8; 8]; // stack - 0x5b0
  let mut v16: u32; // stack - 0x190 | w8 | w9
  let mut v17: [u8; 8]; // q0 | stack - 0x540 | x8
  let mut v18: *mut *mut u32; // d0 | stack - 0x280 | stack - 0x530 | x27 | x8
  let mut v19: *mut *mut u32; // stack - 0x180 | stack - 0x188 | stack - 0x538 | stack - 0x728 | stack - 0x740 | x24 | x28 | x8 | x9
  let mut v20: *mut u32; // d0 | stack - 0x2b8 | x9
  let mut v21: u8; // stack - 0x260 | w8
  let mut v22: u64; // d0 | stack - 0x3e0 | stack - 0x528
  let mut v23: u64; // d0 | stack - 0x3c8
  let mut v24: *mut *mut u32; // d0 | stack - 0x280 | stack - 0x2a0 | stack - 0x530
  let mut v25: *mut *mut u32; // stack - 0x4c8 | stack - 0x710 | stack - 0x758 | x10 | x8
  let mut v26: u64; // d0 | stack - 0x1b0
  let mut v27: u64; // q0 | stack - 0x168 | stack - 0x498
  let mut v28: u32; // stack - 0x524 | stack - 0x528 | w8
  let mut v29: u64; // d0 | stack - 0x3c8 | stack - 0x510
  let mut v30: *mut u32; // d0 | stack - 0x2b8 | stack - 0x4f8
  let mut v31: *mut *mut u32; // d0 | stack - 0x2a0 | stack - 0x4e0
  let mut v32: *mut *mut u32; // stack - 0x188 | stack - 0x490 | stack - 0x738 | x10 | x28 | x8
  let mut v33: *mut *mut u32; // stack - 0x188 | stack - 0x478 | stack - 0x720 | x1 | x10 | x8 | x9
  let mut v34: *mut *mut u32; // stack - 0x270 | stack - 0x438 | stack - 0x6f8 | x8 | x9
  let mut v35: u64; // q0 | stack - 0x418 | stack - 0x568
  let mut v36: *mut *mut u32; // stack - 0x250 | stack - 0x3f8 | stack - 0x6f8 | x10 | x9
  let mut v37: i64; // d0 | stack - 0x338
  let mut v38: [u8; 24]; // stack - 0x558
  let mut v39: *mut u32; // tmp_ldxn | x8
  let mut v40: i64; // tmp_ldxn | x20 | x8
  let mut v41: i64; // tmp_ldxn | x0 | x1 | x25 | x28 | x8 | x9
  let mut v42: *mut u64; // stack - 0x538 | x0
  let mut v43: i64; // q0 | stack - 0x540 | x0 | x1 | x23 | x27 | x8
  let mut v44: *mut *mut u32; // stack - 0x188 | stack - 0x428 | stack - 0x538 | stack - 0x540 | stack - 0x710 | stack - 0x738 | x0 | x10 | x25 | x28 | x8
  let mut v45: u64; // x0 | x11 | x9
  let mut v46: i64; // x10
  let mut v47: i64; // stack - 0x5c0 | x19
  let mut v48: u64; // x23 | x9
  let mut v49: *mut i64; // x0 | x20 | x23
  let mut v50: *mut *mut u32; // stack - 0x188 | stack - 0x538 | x24 | x9
  let mut v51: *mut *mut u32; // stack - 0x710 | x24
  let mut v52: *mut *mut u32; // stack - 0x710 | x26
  let mut v53: *mut *mut u32; // stack - 0x180 | stack - 0x530 | stack - 0x710 | x20 | x27
  let mut v54: *mut *mut u32; // stack - 0x710 | x27
  let mut v55: *mut *mut u32; // stack - 0x710 | x28
  let mut v56: *mut *mut u32; // stack - 0x710 | stack - 0x758 | x10 | x8
  let mut v57: *mut u32; // stack - 0x750 | x9
  let mut v58: *mut *mut u32; // stack - 0x180 | stack - 0x740 | x9
  let mut v59: *mut *mut u32; // stack - 0x188 | stack - 0x738 | x10 | x28 | x9
  let mut v60: *mut *mut u32; // stack - 0x180 | stack - 0x728 | x8 | x9
  let mut v61: *mut *mut u32; // stack - 0x188 | stack - 0x720 | x1 | x10 | x19 | x9
  let mut v62: *mut *mut u32; // d0 | q0 | stack - 0x190 | stack - 0x260 | stack - 0x708 | x9
  let mut v63: *mut *mut u32; // d1 | q0 | stack - 0x180 | stack - 0x700 | x8
  let mut v64: *mut *mut u32; // d1 | q1 | stack - 0x6f8 | x8 | x9
  let mut v65: i64; // q1 | stack - 0x178 | stack - 0x6f0 | x8
  let mut v66: [u8; 16]; // q0 | stack - 0x6e8
  let mut v67: u8; // stack - 0x5e8
  let mut v68: i64; // stack - 0x5c0 | x19
  let mut v69: *mut i64; // stack - 0x188 | stack - 0x590 | x8
  let mut v70: *mut *mut u32; // d0 | stack - 0x280 | stack - 0x2a0 | stack - 0x530 | stack - 0x570
  let mut v71: u64; // q0 | stack - 0x278 | stack - 0x298 | stack - 0x568
  let mut v72: u64; // q0 | stack - 0x3d8 | stack - 0x520
  let mut v73: u64; // stack - 0x3d0 | stack - 0x518 | x9
  let mut v74: u64; // q0 | stack - 0x3c0 | stack - 0x508
  let mut v75: u64; // stack - 0x3b8 | stack - 0x500 | x9
  let mut v76: u64; // q0 | stack - 0x2b0 | stack - 0x4f0
  let mut v77: u64; // stack - 0x2a8 | stack - 0x4e8 | x10
  let mut v78: u64; // q0 | stack - 0x298 | stack - 0x4d8
  let mut v79: u64; // stack - 0x290 | stack - 0x4d0 | x9
  let mut v80: u64; // d0 | stack - 0x4c0
  let mut v81: *mut *mut u32; // q0 | stack - 0x188 | stack - 0x4b8
  let mut v82: u64; // d0 | stack - 0x170 | stack - 0x4a0
  let mut v83: *mut *mut u32; // stack - 0x180 | stack - 0x488 | stack - 0x740 | x9
  let mut v84: u64; // stack - 0x480 | stack - 0x748 | x8 | x9
  let mut v85: *mut *mut u32; // stack - 0x180 | stack - 0x470 | stack - 0x728 | x8 | x9
  let mut v86: u64; // stack - 0x468 | stack - 0x730 | x8 | x9
  let mut v87: u64; // d0 | stack - 0x3f0 | stack - 0x460
  let mut v88: u64; // q0 | stack - 0x3e8 | stack - 0x458
  let mut v89: *mut *mut u32; // stack - 0x450 | stack - 0x710 | x20 | x8
  let mut v90: u64; // d0 | stack - 0x280 | stack - 0x448
  let mut v91: u64; // q0 | stack - 0x278 | stack - 0x440
  let mut v92: *mut u32; // stack - 0x430 | stack - 0x750 | x8 | x9
  let mut v93: *mut *mut u32; // stack - 0x188 | stack - 0x428 | stack - 0x538 | stack - 0x738 | x10 | x28
  let mut v94: *mut *mut u32; // d0 | stack - 0x420 | stack - 0x570
  let mut v95: *mut *mut u32; // stack - 0x410 | stack - 0x710 | x8
  let mut v96: [u8; 16]; // d0 | q0 | stack - 0x3f0
  let mut v97: u64; // q0 | stack - 0x3d8
  let mut v98: u64; // stack - 0x3d0 | x9
  let mut v99: u64; // q0 | stack - 0x3c0
  let mut v100: u64; // stack - 0x3b8 | x9
  let mut v101: *mut u32; // d0 | stack - 0x2b8 | stack - 0x3b0
  let mut v102: u64; // q0 | stack - 0x2b0 | stack - 0x3a8
  let mut v103: u64; // d1 | stack - 0x2a8 | stack - 0x3a0 | x8
  let mut v104: *mut *mut u32; // d0 | q1 | stack - 0x2a0 | stack - 0x398
  let mut v105: u64; // d0 | q0 | stack - 0x298 | stack - 0x390
  let mut v106: u64; // q0 | stack - 0x290 | stack - 0x388 | x9
  let mut v107: u64; // d0 | d1 | stack - 0x280 | stack - 0x380
  let mut v108: u64; // q0 | q1 | stack - 0x278 | stack - 0x378
  let mut v109: *mut *mut u32; // d0 | stack - 0x270 | stack - 0x370 | x8
  let mut v110: u64; // d0 | q0 | stack - 0x368
  let mut v111: *mut *mut u32; // d1 | q0 | stack - 0x258 | stack - 0x360
  let mut v112: *mut *mut u32; // q1 | stack - 0x250 | stack - 0x358 | x9
  let mut v113: *mut *mut u32; // stack - 0x180 | stack - 0x340 | x8
  let mut v114: i64; // q0 | stack - 0x330
  let mut v115: i64; // d1 | stack - 0x328
  let mut v116: i64; // q1 | stack - 0x320
  let mut v117: i64; // d0 | stack - 0x318
  let mut v118: i64; // q0 | stack - 0x310
  let mut v119: [u8; 16]; // q1 | stack - 0x308
  let mut v120: [u8; 16]; // q0 | stack - 0x2f8
  let mut v121: [u8; 16]; // q2 | stack - 0x2e8
  let mut v122: i64; // stack - 0x2d8 | x8
  let mut v123: [u8; 16]; // d0 | d1 | q0 | q1 | stack - 0x2d0 | stack - 0x3e8 | stack - 0x3f0 | stack - 0x458 | stack - 0x460
  let mut v124: u64; // q0 | stack - 0x2b0
  let mut v125: u64; // stack - 0x2a8 | x10 | x8
  let mut v126: u64; // q0 | stack - 0x278 | stack - 0x298
  let mut v127: u64; // stack - 0x290 | x9
  let mut v128: *mut *mut u32; // stack - 0x270 | stack - 0x6f8 | x8 | x9
  let mut v129: u8; // stack - 0x25f | w8
  let mut v130: [u8; 6]; // stack - 0x25e
  let mut v131: *mut *mut u32; // q0 | stack - 0x258 | stack - 0x700 | x8
  let mut v132: *mut *mut u32; // stack - 0x250 | stack - 0x6f8 | x10 | x9
  let mut v133: [u8; 16]; // d0 | q0 | stack - 0x240
  let mut v134: [u8; 16]; // d0 | q0 | stack - 0x230
  let mut v135: [u8; 16]; // d0 | q0 | stack - 0x220
  let mut v136: *mut *mut u32; // stack - 0x210 | stack - 0x6f8 | x8
  let mut v137: [u8; 16]; // d0 | q0 | stack - 0x200
  let mut v138: *mut *mut u32; // stack - 0x1f0 | stack - 0x6f8 | x8 | x9
  let mut v139: *mut *mut u32; // d0 | stack - 0x1e0
  let mut v140: *mut *mut u32; // q0 | stack - 0x1d8 | stack - 0x700
  let mut v141: *mut *mut u32; // stack - 0x1d0 | stack - 0x6f8 | x8 | x9
  let mut v142: [u8; 16]; // d1 | q0 | q1 | stack - 0x1c0
  let mut v143: u64; // q0 | stack - 0x1a8
  let mut v144: u64; // d2 | stack - 0x1a0
  let mut v145: u64; // q2 | stack - 0x198
  let mut v146: u32; // stack - 0x18c
  let mut v147: *mut *mut u32; // q0 | stack - 0x188 | stack - 0x538 | stack - 0x700 | stack - 0x720 | stack - 0x738 | x1 | x10 | x24 | x28 | x9
  let mut v148: *mut *mut u32; // d1 | stack - 0x180 | stack - 0x6f8 | stack - 0x728 | stack - 0x740 | x10 | x27 | x8 | x9
  let mut v149: u32; // stack - 0x178
  let mut v150: u32; // stack - 0x174
  let mut v151: [u8; 16]; // d0 | q0 | stack - 0x170 | stack - 0x6e8
  
  if *((a0 as i64 + 0x2c0) as *mut u8) != 0xff {
    return;
  }
  if *((a0 as i64 + 0x2d0) as *mut u8) != 0xff {
    return;
  }
  if *((a0 as i64 + 0x2e0) as *mut u8) != 0xff {
    return;
  }
  if *((a0 as i64 + 0x2f0) as *mut u8) != 0xff {
    return;
  }
  v47 = *a2;
  v6._0_16_ = __RNvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9EntityMap10read_inner(v47 + 0x28,*((a0 as i64 + 0x300) as *mut u32),*((a0 as i64 + 0x304) as *mut u32));
  v43 = SUB168(v6._0_16_,0);
  if (v43 == 0 || ((**((SUB168(v6._0_16_,8) + 0x18) as *mut *mut *const ()))(&mut v13), v62 as *mut *mut u32 != 0xf3efbf1d17c819b3 as *mut *mut u32 || v13 != 0x752fbe3d67108bf1 as *mut *mut u32)) {
// label_10079edd0:
    __RNvNtNtCsknDSj2gI8Pz_4gpui3app10entity_map18double_lease_panic(0x10776bd6e,4,0x10776be2c,0xf,0x10952dc68);
    /* kuna: unstructured goto to label_10079edf4 */ panic!("kuna: unstructured goto to label_10079edf4");
  }
  __RNvMsf_CsjU9zNRQX3kr_7editor6NtB5_6Editor15buffer_snapshot(&mut v13,v43);
  if v14[0] != 0 {
    if v69 == core::ptr::null_mut__ {
      v16 = 0;
      v69 = v14;
      /* kuna: unstructured goto to label_10079de88 */ panic!("kuna: unstructured goto to label_10079de88");
    }
    v41 = __RNvNtCs8Mbv00yxnRz_4core9panicking9panic_fmt(0x10778d3ca,0x5b,0x10953aab0);
    /* kuna: unstructured goto to label_10079ecfc */ panic!("kuna: unstructured goto to label_10079ecfc");
  }
  v16 = 1;
  if v69 == core::ptr::null_mut__ {
    v16 = 2;
  }
// label_10079de88:
  v148 = v15 as *mut u8;
  v149 = 0;
  v146 = 0;
  v147 = v69 as *mut *mut u32;
  __RNvMsp_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_11BTreeCursorNtNtCs3D23YHuNlAj_7deltadb5chunk9RopeChunkuNtNtB7_9allocator12ArcAllocatorE13seek_to_startCs8hsSsqM5tuH_9delta_app(&mut v16);
  memcpy(v17,&mut v16,0x120);
  v146 = 0;
  v16 = 0;
  v147 = 0x1 as *mut *mut u32;
  v148 = core::ptr::null_mut__;
  if v28 as u32 != 0 { // branch-flip
    v53 = core::ptr::null_mut__;
    loop {
      v44 = (&mut v18)[(v28 as u32) as u64 * 2];
      if (*v44 != 0x1 as *mut u32 || (v45 = (&mut v28)[(v28 as u32) as u64 * 2], *(&mut v44[0xe3] as *mut u32) <= v45)) {
        break;
      }
      __RNvMsp_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_11BTreeCursorNtNtCs3D23YHuNlAj_7deltadb5chunk9RopeChunkuNtNtB7_9allocator12ArcAllocatorE4nextCs8hsSsqM5tuH_9delta_app(v17);
      v4 = *((v44 as i64 + v45 * 0x84 + 0x71c) as *mut u32);
      v48 = v4 as u64;
      if ((CONCAT44(v146,v16) - v53 as i64) as u64) < v48 {
        __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs8hsSsqM5tuH_9delta_app(&mut v16,v53,v48,1,1);
        v53 = v148;
      }
      if v4 != 0 {
        memcpy((v147 as i64 + v53 as i64) as *mut (),(v44 as i64 + v45 * 0x84 + 0x720) as *mut (),v48);
      }
      v53 = (v53 as i64 + v48) as *mut *mut u32;
      v148 = v53;
      if !(v28 as u32 != 0) {
        break;
      }
    }
  }
  else {
    v53 = core::ptr::null_mut__;
  }
  v50 = v147;
  v43 = CONCAT44(v146,v16);
  __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCs3D23YHuNlAj_7deltadb6client14BufferSnapshotECs8hsSsqM5tuH_9delta_app(&mut v13);
  if SUB168(__RINvMNtCs8Mbv00yxnRz_4core3stre12trim_matchesNvMNtNtB5_4char7methodsc13is_whitespaceECs8hsSsqM5tuH_9delta_app(v50,v53),8) != 0 { // branch-flip
    if 0x20 <= v53 { // branch-flip
      v45 = __RNvNtNtCs8Mbv00yxnRz_4core3str5count14do_count_chars(v50,v53);
    }
    else {
      v45 = __RNvNtNtCs8Mbv00yxnRz_4core3str5count23char_count_general_case(v50,v53);
    }
    if 0x2711 <= v45 {
      v13 = 0x10778ce00 as *mut *mut u32;
      v62 = __RNvXsd_NtNtNtCs8Mbv00yxnRz_4core3fmt3num3impyNtB9_7Display3fmt;
      __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(v17,0x10935a765,&mut v13);
// label_10079e178:
      __RINvMCs5yj3heXl1W2_12delta_commonNtB3_11ErrorReport3newNtNtCshxvaOLs88l5_5alloc6string6StringECs8hsSsqM5tuH_9delta_app(&mut v13,v17,0x10952ed00);
      v67 = 0;
      __RNvMs_NtCs8hsSsqM5tuH_9delta_app14feedback_modalNtB4_13FeedbackModal9set_error(a0,&mut v13,a2);
      __RNvMsj_NtNtCsknDSj2gI8Pz_4gpui8elements3divNtB5_12ScrollHandle14scroll_to_item(a0 as i64 + 0x360,1);
      v6._0_16_ = __RNvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9EntityMap10read_inner(v47 + 0x28,*((a0 as i64 + 0x300) as *mut u32),*((a0 as i64 + 0x304) as *mut u32));
      if SUB168(v6._0_16_,0) != 0 {
        (**((SUB168(v6._0_16_,8) + 0x18) as *mut *mut *const ()))(v17);
        if v19 == 0xf3efbf1d17c819b3 as *mut *mut u32 && v17._0_8_ == 0x752fbe3d67108bf1 {
          __RNvXsg_CsjU9zNRQX3kr_7editor6NtB5_6EditorNtNtCsknDSj2gI8Pz_4gpui6window9Focusable12focus_handle(v17,SUB168(v6._0_16_,0),v47);
          __RNvMs6_NtCsknDSj2gI8Pz_4gpui6windowNtB5_11FocusHandle5focus(v17,a1,v47);
          __RNvXsa_NtCsknDSj2gI8Pz_4gpui6windowNtB5_11FocusHandleNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(v17);
          v39 = *v19;
          *v19 = (v39 as i64 + -1) as *mut u32;
          LORelease();
          if v39 != 0x1 as *mut u32 {
            /* kuna: unstructured goto to label_10079e230 */ panic!("kuna: unstructured goto to label_10079e230");
          }
          DataMemoryBarrier(2,1);
// label_10079e22c:
          __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtCs62MBXlXKZmx_8lock_api6rwlock6RwLockNtNtCs4pkbhdAeDpO_11parking_lot10raw_rwlock9RawRwLockINtNtCsbVEi6q7nGrQ_7slotmap5basic7SlotMapNtNtCsknDSj2gI8Pz_4gpui6window7FocusIdNtB2U_8FocusRefEEE9drop_slowB2W_(&mut v19);
          /* kuna: unstructured goto to label_10079e230 */ panic!("kuna: unstructured goto to label_10079e230");
        }
      }
      /* kuna: unstructured goto to label_10079edd0 */ panic!("kuna: unstructured goto to label_10079edd0");
    }
    v6._0_16_ = __RNvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9EntityMap10read_inner(v47 + 0x28,*((a0 as i64 + 800) as *mut u32),*((a0 as i64 + 0x324) as *mut u32));
    v41 = SUB168(v6._0_16_,0);
    if (v41 == 0 || ((**((SUB168(v6._0_16_,8) + 0x18) as *mut *mut *const ()))(&mut v13), v62 as *mut *mut u32 != 0x9795f14247cbf45f as *mut *mut u32 || v13 != 0xe9c9a6241307bfab as *mut *mut u32)) {
      /* kuna: unstructured goto to label_10079edf4 */ panic!("kuna: unstructured goto to label_10079edf4");
    }
    __RNvNtCs8hsSsqM5tuH_9delta_app14feedback_modal22normalized_single_line(&mut v16,*((v41 + 0x58) as *mut u64),*((v41 + 0x60) as *mut u64),0x80,0x107780e1d,9);
    if v16 & 1 != 0 {
      v19 = v148;
      v17._0_8_ = v147 as [u8; 8];
      v18 = CONCAT44(v150,v149) as *mut *mut u32;
      __RINvMCs5yj3heXl1W2_12delta_commonNtB3_11ErrorReport3newNtNtCshxvaOLs88l5_5alloc6string6StringECs8hsSsqM5tuH_9delta_app(&mut v13,v17,0x10952ed00);
      v67 = 0;
      __RNvMs_NtCs8hsSsqM5tuH_9delta_app14feedback_modalNtB4_13FeedbackModal9set_error(a0,&mut v13,a2);
      __RNvMsj_NtNtCsknDSj2gI8Pz_4gpui8elements3divNtB5_12ScrollHandle14scroll_to_item(a0 as i64 + 0x360,2);
      v6._0_16_ = __RNvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9EntityMap10read_inner(v47 + 0x28,*((a0 as i64 + 800) as *mut u32),*((a0 as i64 + 0x324) as *mut u32));
      if SUB168(v6._0_16_,0) != 0 {
        (**((SUB168(v6._0_16_,8) + 0x18) as *mut *mut *const ()))(v17);
        if v19 == 0x9795f14247cbf45f as *mut *mut u32 && v17._0_8_ == 0xe9c9a6241307bfab {
          __RNvXs3_Cs6PNnNduvsdy_10text_inputNtB5_9TextInputNtNtCsknDSj2gI8Pz_4gpui6window9Focusable12focus_handle(v17,SUB168(v6._0_16_,0),v47);
          __RNvMs6_NtCsknDSj2gI8Pz_4gpui6windowNtB5_11FocusHandle5focus(v17,a1,v47);
          __RNvXsa_NtCsknDSj2gI8Pz_4gpui6windowNtB5_11FocusHandleNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(v17);
          v39 = *v19;
          *v19 = (v39 as i64 + -1) as *mut u32;
          LORelease();
          if v39 != 0x1 as *mut u32 {
            /* kuna: unstructured goto to label_10079e230 */ panic!("kuna: unstructured goto to label_10079e230");
          }
          DataMemoryBarrier(2,1);
          /* kuna: unstructured goto to label_10079e22c */ panic!("kuna: unstructured goto to label_10079e22c");
        }
      }
      /* kuna: unstructured goto to label_10079edf4 */ panic!("kuna: unstructured goto to label_10079edf4");
    }
    v60 = v148;
    v61 = v147;
    v11 = CONCAT44(v150,v149);
    v6._0_16_ = __RNvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9EntityMap10read_inner(v47 + 0x28,*((a0 as i64 + 0x340) as *mut u32),*((a0 as i64 + 0x344) as *mut u32));
    v41 = SUB168(v6._0_16_,0);
    if (v41 == 0 || ((**((SUB168(v6._0_16_,8) + 0x18) as *mut *mut *const ()))(&mut v13), v62 as *mut *mut u32 != 0x9795f14247cbf45f as *mut *mut u32 || v13 != 0xe9c9a6241307bfab as *mut *mut u32)) {
      /* kuna: unstructured goto to label_10079edf4 */ panic!("kuna: unstructured goto to label_10079edf4");
    }
    __RNvNtCs8hsSsqM5tuH_9delta_app14feedback_modal22normalized_single_line(&mut v16,*((v41 + 0x58) as *mut u64),*((v41 + 0x60) as *mut u64),0xfe,0x107780e26,0xf);
    if CONCAT44(v146,v16) != 1 {
      v58 = v148;
      v59 = v147;
      v12 = CONCAT44(v150,v149);
      if *((a0 as i64 + 0x400) as *mut i32) != 0 {
        __RNvXs7_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(a0 as i64 + 0x400);
        v41 = *((a0 as i64 + 0x408) as *mut i64);
        if v41 != -1 {
          v40 = *((v41 + 8) as *mut i64);
          *((v41 + 8) as *mut i64) = v40 + -1;
          LORelease();
          if v40 == 1 {
            DataMemoryBarrier(2,1);
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v41,0x50,8);
          }
        }
      }
      *((a0 as i64 + 0x400) as *mut u32) = 0;
      v41 = *((a0 as i64 + 0x3b8) as *mut i64);
      if v41 == 0 {
        v57 = core::ptr::null_mut__;
        v44 = v59;
// label_10079e5a8:
        v70 = v24;
        v71 = v126;
        v96._0_16_ = *((a0 as i64 + 0x3f0) as *mut [u8; 16]);
        if *((a0 as i64 + 0x78) as *mut i64) != -1 { // branch-flip
          __RNvMs5_NtCs8hsSsqM5tuH_9delta_app14feedback_modalNtB5_18SelectedScreenshot19protocol_screenshot(&mut v13,(a0 as i64 + 0x78) as *mut i64);
          v56 = v13;
          v146 = ((v62 as u64) >> 0x20) as u32;
          v16 = v62 as u32;
          v147 = v63;
          v148 = v64;
          v150 = ((v65 as u64) >> 0x20) as u32;
          v149 = v65 as u32;
          v151._0_16_ = v66._0_16_;
        }
        else {
          v56 = 0xffffffffffffffff as *mut *mut u32;
        }
        __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v22,a0);
        __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v23,a0 as i64 + 0x18);
        __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v20,a0 as i64 + 0x30);
        __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v24,a0 as i64 + 0x48);
        if *((a0 as i64 + 0x398) as *mut *mut u64) != core::ptr::null_mut__ { // branch-flip
          (*(**((a0 as i64 + 0x398) as *mut *mut u64) as *mut *const ()))(&mut v13,a0 as i64 + 0x3b0,*((a0 as i64 + 0x3a0) as *mut u64),*((a0 as i64 + 0x3a8) as *mut u64));
          v7._8_8_ = v63 as u64;
          v7._0_8_ = v62 as u64;
          v128 = v64;
          v89 = v13;
        }
        else {
          v89 = core::ptr::null_mut__;
        }
        v95 = core::ptr::null_mut__;
        if *((a0 as i64 + 0x3d0) as *mut *mut u64) != core::ptr::null_mut__ {
          (*(**((a0 as i64 + 0x3d0) as *mut *mut u64) as *mut *const ()))(&mut v13,a0 as i64 + 1000,*((a0 as i64 + 0x3d8) as *mut u64),*((a0 as i64 + 0x3e0) as *mut u64));
          v130 = ((v62 as u64) >> 0x10) as [u8; 6];
          v129 = ((v62 as u64) >> 8) as u8;
          v21 = v62 as u8;
          v131 = v63;
          v132 = v64;
          v95 = v13;
        }
        v87 = v96._0_8_;
        v88 = v96._8_8_;
        v19 = v50;
        v17._0_8_ = v43 as [u8; 8];
        v80 = CONCAT44(v146,v16);
        v10._8_4_ = v149;
        v10._0_8_ = v148 as u64;
        v10._12_4_ = v150;
        v81 = v147;
        v82 = v151._0_8_;
        v27 = v151._8_8_;
        v28._4_4_ = ((v22 as u64) >> 0x20) as u32;
        v28._0_4_ = v22 as u32;
        v72 = v97;
        v73 = v98;
        v29 = v23;
        v74 = v99;
        v75 = v100;
        v77 = v125;
        v30 = v20;
        v76 = v124;
        v25 = v56;
        v79 = v127;
        v31 = v24;
        v78 = v126;
        v32 = v59;
        v83 = v58;
        v33 = v61;
        v85 = v60;
        v34 = v128;
        v90 = v7._0_8_;
        v91 = v7._8_8_;
        v92 = v57;
        v94 = v70;
        v35 = v71;
        v8[1] = v129;
        v8[0] = v21;
        v8._2_6_ = v130;
        v8._8_8_ = v131 as u64;
        v36 = v132;
        v49 = (a0 as i64 + 0xb0) as *mut i64;
        v18 = v53;
        v84 = v12;
        v86 = v11;
        v93 = v44;
        if (*v49 != -1 && (__RNvXs6m_CshvfOvuTnwyl_21delta_remote_protocolNtB6_14SubmitFeedbackNtNtCs8Mbv00yxnRz_4core3cmp9PartialEq2eq(v49,v17) & 1 == 0)) {
          __RNvMNtCsghpBqRFaYSg_4uuid2v4NtB4_4Uuid6new_v4(&mut v13);
          *((a0 as i64 + 0x3f0) as *mut *mut *mut u32) = v13;
          *((a0 as i64 + 0x3f8) as *mut *mut *const ()) = v62;
          v87 = *((a0 as i64 + 0x3f0) as *mut u64);
          v88 = *((a0 as i64 + 0x3f8) as *mut u64);
        }
        v123._8_8_ = v88;
        v123._0_8_ = v87;
        __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v20,v17);
        if v25 != 0xffffffffffffffff as *mut *mut u32 { // branch-flip
          __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v13,&mut v25);
          (**(v10._0_8_ as *mut *mut *const ()))(&mut v26,&mut v27,v10._8_8_,v82);
          v142._8_8_ = v63 as u64;
          v142._0_8_ = v62 as u64;
          v53 = v13;
        }
        else {
          v53 = 0xffffffffffffffff as *mut *mut u32;
        }
        __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v24,&mut v28);
        __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(v7,&mut v29);
        __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v21,&mut v30);
        __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v16,&mut v31);
        if v32 != 0xffffffffffffffff as *mut *mut u32 { // branch-flip
          __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v13,&mut v32);
          v133._8_8_ = v63 as u64;
          v133._0_8_ = v62 as u64;
          v44 = v13;
        }
        else {
          v44 = 0xffffffffffffffff as *mut *mut u32;
        }
        if v33 != 0xffffffffffffffff as *mut *mut u32 { // branch-flip
          __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v13,&mut v33);
          v134._8_8_ = v63 as u64;
          v134._0_8_ = v62 as u64;
          v52 = v13;
        }
        else {
          v52 = 0xffffffffffffffff as *mut *mut u32;
        }
        if v89 != core::ptr::null_mut__ { // branch-flip
          (*(*v89 as *mut *const ()))(&mut v13,&mut v34,v90,v91);
          v135._8_8_ = v63 as u64;
          v135._0_8_ = v62 as u64;
          v136 = v64;
          v54 = v13;
        }
        else {
          v54 = core::ptr::null_mut__;
        }
        if v92 != core::ptr::null_mut__ { // branch-flip
          (**(v92 as *mut *mut *const ()))(&mut v13,&mut v35,v93,v94);
          v137._8_8_ = v63 as u64;
          v137._0_8_ = v62 as u64;
          v138 = v64;
          v55 = v13;
        }
        else {
          v55 = core::ptr::null_mut__;
        }
        if v95 != core::ptr::null_mut__ { // branch-flip
          (*(*v95 as *mut *const ()))(&mut v13,&mut v36,v8._0_8_,v8._8_8_);
          v139 = v62 as *mut *mut u32;
          v140 = v63;
          v141 = v64;
          v51 = v13;
        }
        else {
          v51 = core::ptr::null_mut__;
        }
        v101 = v20;
        v102 = v124;
        v104 = v24;
        v105 = v126;
        v103 = v125;
        v106 = v127;
        v107 = v7._0_8_;
        v108 = v7._8_8_;
        v109 = v128;
        v112 = v132;
        v110 = CONCAT62(v130,CONCAT11(v129,v21));
        v111 = v131;
        v9._4_4_ = v146;
        v9._0_4_ = v16;
        v9._8_8_ = v147 as u64;
        v113 = v148;
        v43 = *v49;
        if v43 != -1 {
          if v43 != 0 {
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*((a0 as i64 + 0xb8) as *mut u64),v43,1);
          }
          v43 = *((a0 as i64 + 0x128) as *mut i64);
          if v43 != -1 {
            if v43 != 0 {
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*((a0 as i64 + 0x130) as *mut u64),v43,1);
            }
            (**((*((a0 as i64 + 0x140) as *mut i64) + 0x20) as *mut *mut *const ()))(*((a0 as i64 + 0x158) as *mut u64),*((a0 as i64 + 0x148) as *mut u64),*((a0 as i64 + 0x150) as *mut u64));
          }
          if *((a0 as i64 + 200) as *mut i64) != 0 {
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*((a0 as i64 + 0xd0) as *mut u64),*((a0 as i64 + 200) as *mut i64),1);
          }
          if *((a0 as i64 + 0xe0) as *mut i64) != 0 {
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*((a0 as i64 + 0xe8) as *mut u64),*((a0 as i64 + 0xe0) as *mut i64),1);
          }
          if *((a0 as i64 + 0xf8) as *mut i64) != 0 {
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*((a0 as i64 + 0x100) as *mut u64),*((a0 as i64 + 0xf8) as *mut i64),1);
          }
          if *((a0 as i64 + 0x110) as *mut i64) != 0 {
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*((a0 as i64 + 0x118) as *mut u64),*((a0 as i64 + 0x110) as *mut i64),1);
          }
          v43 = *((a0 as i64 + 0x160) as *mut i64);
          if (v43 != -1 && (v43 != 0)) {
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*((a0 as i64 + 0x168) as *mut u64),v43,1);
          }
          v43 = *((a0 as i64 + 0x178) as *mut i64);
          if (v43 != -1 && (v43 != 0)) {
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*((a0 as i64 + 0x180) as *mut u64),v43,1);
          }
          if *((a0 as i64 + 0x1a0) as *mut i64) != 0 {
            (**((*((a0 as i64 + 0x1a0) as *mut i64) + 0x20) as *mut *mut *const ()))(*((a0 as i64 + 0x1b8) as *mut u64),*((a0 as i64 + 0x1a8) as *mut u64),*((a0 as i64 + 0x1b0) as *mut u64));
          }
          if *((a0 as i64 + 0x1c0) as *mut i64) != 0 {
            (**((*((a0 as i64 + 0x1c0) as *mut i64) + 0x20) as *mut *mut *const ()))(*((a0 as i64 + 0x1d8) as *mut u64),*((a0 as i64 + 0x1c8) as *mut u64),*((a0 as i64 + 0x1d0) as *mut u64));
          }
          if *((a0 as i64 + 0x1e0) as *mut i64) != 0 {
            (**((*((a0 as i64 + 0x1e0) as *mut i64) + 0x20) as *mut *mut *const ()))(*((a0 as i64 + 0x1f8) as *mut u64),*((a0 as i64 + 0x1e8) as *mut u64),*((a0 as i64 + 0x1f0) as *mut u64));
          }
        }
        *((a0 as i64 + 0xf0) as *mut *mut *mut u32) = v109;
        *((a0 as i64 + 0xf8) as *mut u64) = v110;
        *((a0 as i64 + 0x100) as *mut *mut *mut u32) = v111;
        *((a0 as i64 + 0x108) as *mut *mut *mut u32) = v112;
        *((a0 as i64 + 0x110) as *mut u64) = v9._0_8_;
        *((a0 as i64 + 0x118) as *mut u64) = v9._8_8_;
        *((a0 as i64 + 0x120) as *mut *mut *mut u32) = v113;
        *v49 = v101 as i64;
        *((a0 as i64 + 0xb8) as *mut u64) = v102;
        *((a0 as i64 + 0xc0) as *mut u64) = v103;
        *((a0 as i64 + 200) as *mut *mut *mut u32) = v104;
        *((a0 as i64 + 0xd0) as *mut u64) = v105;
        *((a0 as i64 + 0xd8) as *mut u64) = v106;
        *((a0 as i64 + 0xe0) as *mut u64) = v107;
        *((a0 as i64 + 0xe8) as *mut u64) = v108;
        *((a0 as i64 + 0x128) as *mut *mut *mut u32) = v53;
        *((a0 as i64 + 0x140) as *mut u64) = v26;
        *((a0 as i64 + 0x148) as *mut u64) = v143;
        *((a0 as i64 + 0x150) as *mut u64) = v144;
        *((a0 as i64 + 0x158) as *mut u64) = v145;
        *((a0 as i64 + 0x130) as *mut u64) = v142._0_8_;
        *((a0 as i64 + 0x138) as *mut u64) = v142._8_8_;
        *((a0 as i64 + 0x160) as *mut *mut *mut u32) = v44;
        *((a0 as i64 + 0x168) as *mut u64) = v133._0_8_;
        *((a0 as i64 + 0x170) as *mut u64) = v133._8_8_;
        *((a0 as i64 + 0x178) as *mut *mut *mut u32) = v52;
        *((a0 as i64 + 0x180) as *mut u64) = v134._0_8_;
        *((a0 as i64 + 0x188) as *mut u64) = v134._8_8_;
        *((a0 as i64 + 400) as *mut u64) = v123._0_8_;
        *((a0 as i64 + 0x198) as *mut u64) = v123._8_8_;
        *((a0 as i64 + 0x1a0) as *mut *mut *mut u32) = v54;
        *((a0 as i64 + 0x1a8) as *mut u64) = v135._0_8_;
        *((a0 as i64 + 0x1b0) as *mut u64) = v135._8_8_;
        *((a0 as i64 + 0x1b8) as *mut *mut *mut u32) = v136;
        *((a0 as i64 + 0x1c0) as *mut *mut *mut u32) = v55;
        *((a0 as i64 + 0x1c8) as *mut u64) = v137._0_8_;
        *((a0 as i64 + 0x1d0) as *mut u64) = v137._8_8_;
        *((a0 as i64 + 0x1d8) as *mut *mut *mut u32) = v138;
        *((a0 as i64 + 0x1e0) as *mut *mut *mut u32) = v51;
        *((a0 as i64 + 0x1f8) as *mut *mut *mut u32) = v141;
        *((a0 as i64 + 0x1e8) as *mut *mut *mut u32) = v139;
        *((a0 as i64 + 0x1f0) as *mut *mut *mut u32) = v140;
        v40 = *((a0 as i64 + 0x390) as *mut i64);
        v43 = *((v40 + 0x10) as *mut i64);
        v41 = *((a0 as i64 + 0x388) as *mut i64);
        memcpy(&mut v13,v17,0x150);
        v68 = v47;
        v6._0_16_ = (**((v40 + 0x28) as *mut *mut *const ()))(v41 + (v43 - 1 & 0xfffffffffffffff0) + 0x10,&mut v13,v47);
        __RNvMs6_NtCsknDSj2gI8Pz_4gpui6windowNtB5_11FocusHandle5focus(a0 as i64 + 0x200,a1,v47);
        v2 = *(&mut a2[1] as *mut u32);
        v3 = *((a2 as i64 + 0xc) as *mut u32);
        v43 = a2[2];
        if (v43 != -1 && (v41 = *((v43 + 8) as *mut i64), *((v43 + 8) as *mut i64) = v41 + 1, v41 < 0)) {
          (*(SoftwareBreakpoint(1,0x10079ee28) as *mut *const ()))(); // jump-as-call, return-dupe
          return;
        }
        v62 = SUB168(*((a1 + 0x1a20) as *mut [u8; 16]),8);
        v13 = SUB168(*((a1 + 0x1a20) as *mut [u8; 16]),0);
        v64 = SUB168(*((a1 + 0x1a30) as *mut [u8; 16]),8);
        v63 = SUB168(*((a1 + 0x1a30) as *mut [u8; 16]),0);
        v65 = *((a1 + 0x1a40) as *mut i64);
        __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App13prepare_spawn(&mut v37,v47,0x1095341c0);
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
        v49 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x278,8) as *mut i64;
        if v49 != core::ptr::null_mut__ { // branch-flip
          *v49 = v13 as i64;
          v49[1] = v62 as i64;
          v49[2] = v63 as i64;
          v49[3] = v64 as i64;
          v49[4] = v65;
          v49[5] = SUB168(v6._0_16_,0);
          v49[6] = SUB168(v6._0_16_,8);
          *(&mut v49[7] as *mut u32) = v2;
          *((v49 as i64 + 0x3c) as *mut u32) = v3;
          v49[8] = v43;
          v43 = a2[4];
          v49[9] = a2[3];
          v49[10] = v43;
          v49[0xb] = v37;
          v49[0xc] = v114;
          v49[0xd] = v115;
          v49[0xe] = v116;
          v49[0xf] = v117;
          v49[0x10] = v118;
          v49[0x17] = v122;
          *(&mut v49[0x15] as *mut [u8; 16]) = v121._0_16_;
          *(&mut v49[0x13] as *mut [u8; 16]) = v120._0_16_;
          *(&mut v49[0x11] as *mut [u8; 16]) = v119._0_16_;
          *(&mut v49[0x4e] as *mut u8) = 0;
          __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
          v42 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x10,8) as *mut u64;
          if v42 != core::ptr::null_mut__ {
            *v42 = v49 as u64;
            v42[1] = 0x10952eb88;
            __RINvMNtCshe69um9x0vu_9scheduler8executorNtB3_13LocalExecutor5spawnINtNtCs8Mbv00yxnRz_4core3pin3PinINtNtCshxvaOLs88l5_5alloc5boxed3BoxDNtNtNtB17_6future6future6Futurep6OutputuEL_EEECs8hsSsqM5tuH_9delta_app(&mut v13,v47 + 0x298,v42,0x10952e9e8,0x1095341c0);
            __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtB4_6option6OptionINtNtCshe69um9x0vu_9scheduler8executor4TaskuEEECs8hsSsqM5tuH_9delta_app(a0 as i64 + 0x2c0);
            v6._8_8_ = v62 as u64;
            v6._0_8_ = v13 as u64;
            *((a0 as i64 + 0x2c0) as *mut [u8; 16]) = v6._0_16_;
            __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App6notify(v47,v2,v3);
            return;
          }
        }
        else {
          __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x278);
        }
        __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x10);
// label_10079edb8:
        __RNvNtCs8Mbv00yxnRz_4core9panicking5panic(_internal_error__entered_unreachable_codeidnameraw_inputinputis_input_completethought_signatureLanguageModelProviderIdstatussynceddiscoveredfailederrorlocalaccountthread_idjoin_iddelta_urlweb_urlmodeloutcometimingtokensmodel_request_countpre_turn_msturn_mspost_turn_sync_msinput_tokenscache_creation_input_tokenscache_read_input_tokensoutput_tokenstotal_input_tokenstotal_tokensresultsbuffertranscript_sectionsgenerated_titlesummaryparticipant_namesstart_bytelabelThreadDataSnapshotMetadatahistory_versionsegmentsThreadDataSegmentMetadatasegment_indexanchorbuffer_byte_offsetuser_promptreplay_blockerstranscriptintentshistory_idrequires_reloadrequires_reload_causerequires_reload_flag_age_msrejected_delta_idrejectionunpushed_delta_countunpushed_deltastimeline_iditem_countsize_bytesThreadTreeRowparent_idkindarchivedagent_spawnedcurrentcreated_at_utcindexIncludeExclude_,0x28,0x109534f60);
        /* kuna: unstructured goto to label_10079edd0 */ panic!("kuna: unstructured goto to label_10079edd0");
      }
      v146 = 0;
      v16 = 0;
      v147 = 0x1 as *mut *mut u32;
      v148 = core::ptr::null_mut__;
      v20 = &mut v16;
      v45 = *((v41 + 0x28) as *mut u64);
      if v45 != 0 { // branch-flip
        v48 = *((v41 + 0x10) as *mut u64);
        v1 = 0;
        if v48 <= *((v41 + 0x20) as *mut u64) {
          v1 = v48;
        }
        v46 = *((v41 + 0x20) as *mut u64) - v1;
        v40 = v45 - (v48 - v46);
        if v45 < v48 - v46 || v40 == 0 {
          v40 = 0;
          v48 = v46 + v45;
        }
      }
      else {
        v46 = 0;
        v48 = 0;
        v40 = 0;
      }
      v63 = *((v41 + 0x18) as *mut *mut *mut u32);
      v13 = &mut v63[v46 * 0x13];
      v62 = &mut v63[v48 * 0x13] as *mut *mut u32;
      v64 = &mut v63[v40 * 0x13];
      v41 = __RNvYNtNtCs8hsSsqM5tuH_9delta_app14feedback_modal17PerformanceWriterNtNtCs82bWklYMk3w_3std2io5Write9write_allB6_(&mut v16,0x10776d7ec,1);
      if v41 != 0 { // branch-flip
// label_10079ecfc:
        v44 = __RNvMs0_NtCsiplOEWqr4uH_10serde_json5errorNtB5_5Error2io(v41) as *mut *mut u32;
        v41 = CONCAT44(v146,v16);
// label_10079ed08:
        if v41 != 0 {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v147,v41,1);
        }
      }
      else {
        if (v48 * 0x98 + v46 * -0x98 >> 3) * -0x79435e50d79435e5 != 0 || v40 != 0 { // branch-flip
          v129 = 0x1;
        }
        else {
          v41 = __RNvYNtNtCs8hsSsqM5tuH_9delta_app14feedback_modal17PerformanceWriterNtNtCs82bWklYMk3w_3std2io5Write9write_allB6_(&mut v16,0x10776d7f0,1);
          if v41 != 0 {
            /* kuna: unstructured goto to label_10079ecfc */ panic!("kuna: unstructured goto to label_10079ecfc");
          }
          v129 = b'\0';
        }
        v21 = 0;
        v131 = &mut v20;
        v44 = __RINvXs2_NtNtNtCshxvaOLs88l5_5alloc11collections9vec_deque4iterINtB6_4IterNtNtNtCsknDSj2gI8Pz_4gpui8profiler4hang22SerializedHangIncidentENtNtNtNtCs8Mbv00yxnRz_4core4iter6traits8iterator8Iterator8try_folduNCINvNvB2b_12try_for_each4callRB19_INtNtB2j_6result6ResultuNtNtCsiplOEWqr4uH_10serde_json5error5ErrorENCINvYQINtNtB4h_3ser10SerializerQNtNtCs8hsSsqM5tuH_9delta_app14feedback_modal17PerformanceWriterENtNtCslyhr8wrNgdB_10serde_core3ser10Serializer11collect_seqRINtB8_8VecDequeB19_EE0E0B3P_EB5v_(&mut v13,&mut v21) as *mut *mut u32;
        if v44 != core::ptr::null_mut__ {
          v41 = CONCAT44(v146,v16);
          /* kuna: unstructured goto to label_10079ed08 */ panic!("kuna: unstructured goto to label_10079ed08");
        }
        if v21 & 1 != 0 {
          /* kuna: unstructured goto to label_10079edb8 */ panic!("kuna: unstructured goto to label_10079edb8");
        }
        if (v129 != b'\0' && (v41 = __RNvYNtNtCs8hsSsqM5tuH_9delta_app14feedback_modal17PerformanceWriterNtNtCs82bWklYMk3w_3std2io5Write9write_allB6_(*v131,0x10776d7f0,1), v41 != 0)) {
          /* kuna: unstructured goto to label_10079ecfc */ panic!("kuna: unstructured goto to label_10079ecfc");
        }
        v13 = CONCAT44(v146,v16) as *mut *mut u32;
        v62 = v147 as *mut *const ();
        v63 = v148;
        __RNvXsE_NtCs4z3ic4TTpvl_5bytes5bytesNtB5_5BytesINtNtCs8Mbv00yxnRz_4core7convert4FromINtNtCshxvaOLs88l5_5alloc3vec3VechEE4from(v17,&mut v13);
        v7._8_4_ = v28 as u32;
        v7._0_8_ = v18 as u64;
        v7._12_4_ = v28._4_4_;
        v44 = v19;
        if v17._0_8_ != 0 {
          v57 = v17._0_8_ as *mut u32;
          v24 = v18;
          v126 = v7._8_8_;
          /* kuna: unstructured goto to label_10079e5a8 */ panic!("kuna: unstructured goto to label_10079e5a8");
        }
      }
      v17._0_8_ = v44 as [u8; 8];
      v13 = v17 as *mut *mut u32;
      v62 = __RNvXs3_NtCsiplOEWqr4uH_10serde_json5errorNtB5_5ErrorNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
      __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(v38,0x10935a70c,&mut v13);
      __RINvMCs5yj3heXl1W2_12delta_commonNtB3_11ErrorReport3newNtNtCshxvaOLs88l5_5alloc6string6StringECs8hsSsqM5tuH_9delta_app(&mut v13,v38,0x1095341d8);
      __RNvMs_NtCs8hsSsqM5tuH_9delta_app14feedback_modalNtB4_13FeedbackModal9set_error(a0,&mut v13,a2);
      __RNvMs6_NtCsknDSj2gI8Pz_4gpui6windowNtB5_11FocusHandle5focus(a0 as i64 + 0x280,a1,v47);
      __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsiplOEWqr4uH_10serde_json5error5ErrorECs8hsSsqM5tuH_9delta_app(v17);
      if ((v59 as i64 - 1) as u64) <= 0xfffffffffffffffd {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v58,v59,1);
      }
// label_10079e3a4:
      if ((v61 as i64 - 1) as u64) <= 0xfffffffffffffffd {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v60,v61,1);
      }
// label_10079e230:
      if v43 != 0 {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v50,v43,1);
        return;
      }
      return;
    }
    v19 = v148;
    v17._0_8_ = v147 as [u8; 8];
    v18 = CONCAT44(v150,v149) as *mut *mut u32;
    __RINvMCs5yj3heXl1W2_12delta_commonNtB3_11ErrorReport3newNtNtCshxvaOLs88l5_5alloc6string6StringECs8hsSsqM5tuH_9delta_app(&mut v13,v17,0x10952ed00);
    v67 = 0;
    __RNvMs_NtCs8hsSsqM5tuH_9delta_app14feedback_modalNtB4_13FeedbackModal9set_error(a0,&mut v13,a2);
    __RNvMsj_NtNtCsknDSj2gI8Pz_4gpui8elements3divNtB5_12ScrollHandle14scroll_to_item(a0 as i64 + 0x360,3);
    v6._0_16_ = __RNvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9EntityMap10read_inner(v47 + 0x28,*((a0 as i64 + 0x340) as *mut u32),*((a0 as i64 + 0x344) as *mut u32));
    if SUB168(v6._0_16_,0) != 0 {
      (**((SUB168(v6._0_16_,8) + 0x18) as *mut *mut *const ()))(v17);
      if v19 == 0x9795f14247cbf45f as *mut *mut u32 && v17._0_8_ == 0xe9c9a6241307bfab {
        __RNvXs3_Cs6PNnNduvsdy_10text_inputNtB5_9TextInputNtNtCsknDSj2gI8Pz_4gpui6window9Focusable12focus_handle(v17,SUB168(v6._0_16_,0),v47);
        __RNvMs6_NtCsknDSj2gI8Pz_4gpui6windowNtB5_11FocusHandle5focus(v17,a1,v47);
        __RNvXsa_NtCsknDSj2gI8Pz_4gpui6windowNtB5_11FocusHandleNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(v17);
        v39 = *v19;
        *v19 = (v39 as i64 + -1) as *mut u32;
        LORelease();
        if v39 == 0x1 as *mut u32 {
          DataMemoryBarrier(2,1);
          __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtCs62MBXlXKZmx_8lock_api6rwlock6RwLockNtNtCs4pkbhdAeDpO_11parking_lot10raw_rwlock9RawRwLockINtNtCsbVEi6q7nGrQ_7slotmap5basic7SlotMapNtNtCsknDSj2gI8Pz_4gpui6window7FocusIdNtB2U_8FocusRefEEE9drop_slowB2W_(&mut v19);
        }
        /* kuna: unstructured goto to label_10079e3a4 */ panic!("kuna: unstructured goto to label_10079e3a4");
      }
    }
// label_10079edf4:
    __RNvNtNtCsknDSj2gI8Pz_4gpui3app10entity_map18double_lease_panic(0x10776bd6e,4,0x10776be01,0x15,0x10952dc68);
  }
  else {
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v42 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x2e,1) as *mut u64;
    if v42 != core::ptr::null_mut__ {
      *v42 = dat_107780def;
      v42[1] = dat_107780df7;
      v42[2] = dat_107780dff;
      v42[3] = CONCAT26(dat_107780e0d,dat_107780e07);
      v5._2_14_ = dat_107780e0f;
      v5._0_2_ = dat_107780e0d;
      *((v42 as i64 + 0x1e) as *mut [u8; 16]) = v5._0_16_;
      v19 = v42 as *mut *mut u32;
      v17._0_8_ = 0x2e;
      v18 = 0x2e as *mut *mut u32;
      /* kuna: unstructured goto to label_10079e178 */ panic!("kuna: unstructured goto to label_10079e178");
    }
  }
  __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0x2e);
  (*(SoftwareBreakpoint(1,0x10079ee28) as *mut *const ()))();
  return;
}