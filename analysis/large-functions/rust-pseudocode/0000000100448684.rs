// Kuna 1.906 unsafe Rust pseudocode, not original or necessarily buildable source.
// Binary SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// Address: 0x100448684
// Symbol: __RNvMs0_NtNtCs8hsSsqM5tuH_9delta_app18native_thread_view4paneNtB7_16NativeThreadView18open_worktree_file
// Demangled: <delta_app::native_thread_view::NativeThreadView>::open_worktree_file

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMs0_NtNtCs8hsSsqM5tuH_9delta_app18native_thread_view4paneNtB7_16NativeThreadView18open_worktree_file(mut a0: *mut u64, mut a1: i64, mut a2: *mut [u8; 16], mut a3: *mut [u8; 16], mut a4: *mut [u8; 16], mut a5: *mut i64, mut a6: u8, mut a7: u8, mut a8: *mut [u8; 16], mut a9: u8, mut a10: u64, mut a11: u64, mut a12: u64, mut a13: i64, mut a14: *mut i64) // return-dupe x4
{
  let mut v1: *mut i64; // x8
  let mut v2: u8; // stack - 0xa654 | w8 | w9
  let mut v3: [u8; 16]; // q0 | stack - 0x7a34 | stack - 0x7a38 | stack - 0x7a3c | stack - 0x7a40 | stack - 0xa568 | stack - 0xa5a4 | stack - 0xa5a8
  let mut v4: [u8; 16]; // q1 | stack - 0x7a28 | stack - 0xa588
  let mut v5: [u8; 16]; // q2 | stack - 0x15f0 | stack - 0x7aac | stack - 0x7ab0
  let mut v6: [u8; 16]; // d0 | q0 | ram 0x10953cfe8 | stack + 0x28 | stack - 0x7a44 | stack - 0x7a48 | stack - 0x7a4c | stack - 0x7a50 | stack - 0x7ab8 | stack - 0x9008 | stack - 0x9010 | stack - 0xa518 | stack - 0xa648 | x0 | x27 | x8 | x9
  let mut v7: [u8; 16]; // d1 | q1 | ram 0x10953cff8 | ram 0x10953d000 | stack - 0x7a34 | stack - 0x7a38 | stack - 0x7a3c | stack - 0x7a40 | stack - 0x8ff8 | stack - 0x9000
  let mut v8: [u8; 16]; // q0 | stack - 0x7a40 | stack - 0x7a50 | stack - 0x7abf | x1:x0
  let mut v9: [u8; 16]; // stack - 0xa51f
  let mut v10: [u8; 16]; // stack - 0x7abf
  let mut v11: u8; // stack + 0x8 | w27
  let mut v12: i32; // stack + 0x20 | w19
  let mut v13: *mut i64; // stack + 0x30 | stack - 0xa680 | x19 | x23 | x26 | x8
  let mut v14: u32; // stack - 0x7a38 | stack - 0x7a48 | stack - 0xa598 | w19 | w8
  let mut v15: u32; // stack - 0x7a48
  let mut v16: u32; // stack - 0x7a44
  let mut v17: u32; // stack - 0x7a44
  let mut v18: u64; // d0 | stack - 0xa640
  let mut v19: u32; // stack - 0x7a48 | stack - 0x7a50 | stack - 0xa5d0 | w8
  let mut v20: i64; // d0 | stack - 0xa608 | x8
  let mut v21: [u8; 8]; // q0 | stack - 0x7ac0 | w8
  let mut v22: u32; // stack - 0x7a50 | stack - 0xa5d0 | w8
  let mut v23: u32; // stack - 0xa5b8 | w8
  let mut v24: u32; // stack - 0x7a38 | stack - 0xa598 | w19 | w8
  let mut v25: [u8; 8]; // q0 | stack - 0xa520 | stack - 0xa550 | w8
  let mut v26: *mut [u8; 16]; // d0 | q0 | stack - 0x7a48 | stack - 0x9100 | stack - 0xa5c8
  let mut v27: u32; // stack - 0x7a50 | stack - 0xa578 | stack - 0xa5b8 | w8
  let mut v28: u8; // stack - 0xa558 | w8
  let mut v29: u32; // stack - 0x7a48 | stack - 0x7a50
  let mut v30: u32; // stack - 0x7a38 | stack - 0xa598 | w19 | w8
  let mut v31: u64; // stack + 0x18 | stack - 0xa5d8 | x24
  let mut v32: *mut i64; // stack - 0xa610 | x8
  let mut v33: u64; // d0 | stack - 0x90e0
  let mut v34: u64; // d0 | stack - 0xa540
  let mut v35: [u8; 5416]; // stack - 0x1598
  let mut v36: *mut i64; // d0 | stack - 0xa620 | x8
  let mut v37: *mut i64; // q0 | stack - 0xa618 | x8
  let mut v38: [u8; 5120]; // stack - 0x8ff0
  let mut v39: bool; // tmpzr | w23 | w25 | zr
  let mut v40: i64; // stack + 0x28 | stack - 0x7ab8 | stack - 0x9008 | stack - 0xa518 | stack - 0xa648 | tmp_ldxn | x0 | x1 | x8 | x9
  let mut v41: i64; // tmp_ldxn | x8
  let mut v42: i32; // w0
  let mut v43: *mut u64; // x0
  let mut v44: *mut [u8; 16]; // stack + 0x0 | stack - 0xa570 | stack - 0xa690 | stack - 0xa698 | x1 | x10 | x19 | x8
  let mut v45: i64; // x1
  let mut v46: *mut [u8; 16]; // q0 | stack - 0x7a48 | stack - 0x7ac0 | stack - 0x9008 | stack - 0xa5c0 | stack - 0xa5c8 | stack - 0xa698 | x0 | x1 | x19
  let mut v47: *mut u32; // stack - 0x7a40 | stack - 0x7a48 | x20
  let mut v48: *mut u64; // x21
  let mut v49: i64; // tmp_ldxn | x0 | x22 | x8
  let mut v50: *mut [u8; 16]; // stack - 0x7a38 | x23
  let mut v51: u64; // q0 | stack + 0x18 | stack - 0xa5d8 | x2 | x24
  let mut v52: *mut [u8; 16]; // stack - 0xa510 | stack - 0xa650 | x0 | x20 | x22 | x24 | x3 | x8
  let mut v53: *mut [u8; 16]; // q0 | stack - 0x7a40 | stack - 0x7a48 | stack - 0x7a50 | stack - 0x7ab8 | stack - 0x7ac0 | stack - 0x9010 | stack - 0xa518 | stack - 0xa5c0 | stack - 0xa5c8 | stack - 0xa668 | stack - 0xa698 | x0 | x1 | x19 | x2 | x23 | x25 | x8
  let mut v54: u32; // stack - 0xa674 | w21 | w27 | w8
  let mut v55: u64; // stack + 0x10 | stack - 0x7a48 | stack - 0x9008 | x20 | x27
  let mut v56: i64; // d8 | q0 | tmp_ldxn | x1 | x8
  let mut v57: *mut [u8; 16]; // stack - 0xa698 | x1 | x19 | x8
  let mut v58: *mut [u8; 16]; // stack + 0x0 | stack - 0xa570 | stack - 0xa690 | x10 | x8
  let mut v59: u8; // stack - 0xa638 | w8
  let mut v60: u64; // d1 | stack - 0xa630
  let mut v61: u64; // q1 | stack - 0xa628
  let mut v62: u64; // q0 | stack - 0xa600
  let mut v63: u64; // stack - 0xa5f8 | x8
  let mut v64: [u8; 16]; // q0 | stack - 0xa5f0
  let mut v65: u32; // stack - 0xa5e0 | w8
  let mut v66: u32; // stack - 0x7a4c | stack - 0xa5cc
  let mut v67: *mut [u8; 16]; // q0 | stack - 0x7a48 | stack - 0x7ac0 | stack - 0x9010 | stack - 0xa5c8 | x19 | x25
  let mut v68: *mut [u8; 16]; // stack - 0x7a40 | stack - 0x7ab8 | stack - 0x9008 | stack - 0xa5c0 | x19 | x25 | x8
  let mut v69: u32; // stack - 0xa5b4
  let mut v70: u32; // stack - 0xa5b0
  let mut v71: u32; // stack - 0xa5ac
  let mut v72: u32; // stack - 0xa5a8
  let mut v73: [u8; 12]; // stack - 0xa5a4
  let mut v74: u32; // stack - 0xa594 | w25
  let mut v75: i64; // stack - 0xa590
  let mut v76: u64; // stack - 0xa588
  let mut v77: *mut [u8; 16]; // stack - 0xa580 | x8
  let mut v78: u32; // stack - 0x7a4c | stack - 0xa574 | stack - 0xa5b4
  let mut v79: u32; // stack - 0x7a48 | stack - 0xa570 | stack - 0xa5b0
  let mut v80: u32; // stack - 0x7a44 | stack - 0xa56c | stack - 0xa5ac
  let mut v81: u32; // stack - 0xa568
  let mut v82: [u8; 12]; // stack - 0xa564
  let mut v83: [u8; 7]; // stack - 0xa557
  let mut v84: [u8; 16]; // q0 | stack - 0xa550
  let mut v85: u64; // q0 | stack - 0xa538
  let mut v86: u64; // d1 | stack - 0xa530
  let mut v87: u64; // q1 | stack - 0xa528
  let mut v88: *mut [u8; 16]; // stack - 0xa518 | stack - 0xa668 | x2 | x23 | x25
  let mut v89: *mut [u8; 16]; // stack - 0xa510 | stack - 0xa580 | stack - 0xa650 | x20 | x22 | x24 | x3 | x8
  let mut v90: u64; // stack - 0xa070
  let mut v91: *mut [u8; 16]; // q0 | stack - 0x7a40 | stack - 0x90f8 | stack - 0xa5c0 | x8
  let mut v92: u64; // stack - 0x90f0 | x8
  let mut v93: u64; // q0 | stack - 0x90d8
  let mut v94: u64; // d1 | stack - 0x90d0
  let mut v95: u64; // q1 | stack - 0x90c8
  let mut v96: u64; // d0 | stack - 0x90c0
  let mut v97: u64; // q0 | stack - 0x90b8
  let mut v98: u64; // d1 | stack - 0x90b0
  let mut v99: u64; // q1 | stack - 0x90a8
  let mut v100: u64; // d0 | stack - 0x90a0
  let mut v101: u64; // q0 | stack - 0x9098
  let mut v102: u64; // d1 | stack - 0x9090
  let mut v103: u64; // q1 | stack - 0x9088
  let mut v104: u64; // d0 | stack - 0x9080
  let mut v105: [u8; 7]; // stack - 0x9078
  let mut v106: u8; // stack - 0x9071
  let mut v107: [u8; 7]; // stack - 0x9070
  let mut v108: i64; // q0 | stack - 0x9069
  let mut v109: [u8; 16]; // d0 | q0 | stack - 0x9060
  let mut v110: u32; // stack - 0x9050 | w8 | w9
  let mut v111: u64; // d0 | ram 0x10950a940 | stack - 0x9010 | stack - 0x9040
  let mut v112: u64; // q0 | ram 0x10950a948 | stack - 0x9008 | stack - 0x9038
  let mut v113: u64; // d1 | ram 0x10950a950 | stack - 0x9000 | stack - 0x9030
  let mut v114: u64; // q1 | ram 0x10950a958 | stack - 0x8ff8 | stack - 0x9028
  let mut v115: u64; // d0 | stack - 0x9020
  let mut v116: u64; // q0 | stack - 0x9018
  let mut v117: u64; // d0 | stack - 0x7bf0
  let mut v118: u64; // q0 | stack - 0x7be8
  let mut v119: u64; // stack - 0x7be0 | x8
  let mut v120: *mut [u8; 16]; // d0 | stack - 0x7bd8 | stack - 0x9100
  let mut v121: *mut [u8; 16]; // q0 | stack - 0x7bd0 | stack - 0x90f8
  let mut v122: u64; // stack - 0x7bc8 | stack - 0x90f0 | x8
  let mut v123: [u8; 16]; // q0 | stack - 0x7bc0
  let mut v124: u64; // d0 | stack - 0x7bb0 | stack - 0xa640
  let mut v125: u64; // d1 | stack - 0x7ba0 | stack - 0xa630
  let mut v126: u64; // q1 | stack - 0x7b98 | stack - 0xa628
  let mut v127: *mut i64; // d0 | stack - 0x7b90 | stack - 0xa620
  let mut v128: *mut i64; // q0 | stack - 0x7b88 | stack - 0xa618
  let mut v129: *mut i64; // stack - 0x7b80 | stack - 0xa610 | x8
  let mut v130: i64; // d0 | stack - 0x7b78
  let mut v131: i64; // q0 | stack - 0x7b70
  let mut v132: i64; // d1 | stack - 0x7b68
  let mut v133: i64; // q1 | stack - 0x7b60
  let mut v134: i64; // d0 | stack - 0x7b58
  let mut v135: i64; // q0 | stack - 0x7b50
  let mut v136: i64; // d1 | stack - 0x7b48
  let mut v137: i64; // q1 | stack - 0x7b40
  let mut v138: i64; // d0 | stack - 0x7b38
  let mut v139: i64; // q0 | stack - 0x7b30
  let mut v140: i64; // d1 | stack - 0x7b28
  let mut v141: i64; // q1 | stack - 0x7b20
  let mut v142: i64; // d0 | stack - 0x7b18
  let mut v143: i64; // q0 | stack - 0x7b10
  let mut v144: i64; // d1 | stack - 0x7b08
  let mut v145: i64; // q1 | stack - 0x7b00
  let mut v146: [u8; 16]; // q0 | q1 | stack - 0x7af0
  let mut v147: [u8; 16]; // q0 | q1 | stack - 0x7ae0
  let mut v148: u64; // stack - 0x7ad0 | x8 | x9
  let mut v149: i64; // stack - 0x7a40 | stack - 0x7ab8 | stack - 0xa5c0 | x25 | x8
  let mut v150: u32; // stack - 0x7ab0 | w8
  let mut v151: [u8; 12]; // stack - 0x7aac
  let mut v152: [u8; 16]; // q1 | stack - 0x7aa0
  let mut v153: u64; // d0 | stack - 0x7a90
  let mut v154: u64; // q0 | stack - 0x7a88
  let mut v155: u64; // d0 | stack - 0x7a80
  let mut v156: u64; // q0 | stack - 0x7a78
  let mut v157: u64; // d2 | stack - 0x7a70
  let mut v158: u64; // q2 | stack - 0x7a68
  let mut v159: u64; // stack - 0x7a60 | x8
  let mut v160: u32; // stack - 0x7a44 | stack - 0x7a4c | stack - 0xa5cc
  let mut v161: u32; // stack - 0x7a44 | stack - 0x7a4c
  let mut v162: u32; // stack - 0x7a40
  let mut v163: u32; // stack - 0x7a3c
  let mut v164: u32; // stack - 0x7a34 | stack - 0xa594 | w25
  let mut v165: i64; // d1 | stack - 0x7a30 | stack - 0xa590 | x0
  let mut v166: i64; // q2 | stack - 0x7a18
  let mut v167: i64; // stack - 0x7a10 | x8
  let mut v168: [u8; 16]; // q0 | stack - 0x1600 | stack - 0x7ac0
  let mut v169: [u8; 16]; // q1 | stack - 0x15e0 | stack - 0x7aa0
  let mut v170: u64; // d0 | stack - 0x15d0 | stack - 0x7a90
  let mut v171: u64; // q0 | stack - 0x15c8 | stack - 0x7a88
  let mut v172: u64; // d0 | stack - 0x15c0 | stack - 0x7a80
  let mut v173: u64; // q0 | stack - 0x15b8 | stack - 0x7a78
  let mut v174: u64; // d2 | stack - 0x15b0 | stack - 0x7a70
  let mut v175: u64; // q2 | stack - 0x15a8 | stack - 0x7a68
  let mut v176: u64; // stack - 0x15a0 | stack - 0x7a60 | x8
  
  v11 = a9;
  v12 = a12 as i32;
  v90 = 0;
  if a9 == 0 {
    if a12 as i32 == 0 {
      __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtB4_6option6OptionINtNtCshe69um9x0vu_9scheduler8executor4TaskuEEECs8hsSsqM5tuH_9delta_app(a1 + 0x30b8);
      *((a1 + 0x30b8) as *mut u8) = 0xff;
    }
    __RNvMs_NtCs8IpwkmZUuEM_11thread_view15cursor_presenceNtB4_14CursorPresence14stop_following(a1 + 0x1420);
  }
  v13 = a14;
  v40 = a13;
  v55 = a10;
  v8._0_16_ = *a2;
  v161 = SUB164(v8._0_16_,0xc);
  v29 = SUB164(v8._0_16_,8);
  v160 = SUB164(v8._0_16_,4);
  v19 = SUB164(v8._0_16_,0);
  __RNvMsa_NtCsd3o7nXBhynO_6thread9worktreesNtB7_6Thread8worktree(&mut v18,a1,&mut v19);
  v2 = *(a5 as *mut u8);
  v54 = v11 as u32;
  if (v59 != 0x2 && (v2 != 0xff)) {
    __RINvMsV_NtCs3D23YHuNlAj_7deltadb6clientINtB6_7ReplicaNtNtB8_8worktree8WorktreeE6updateINtNtCs8Mbv00yxnRz_4core6option6OptionTNtNtCsbDOmPPY3Dh7_4path8rel_path10RelPathBufNtNtCs5yj3heXl1W2_12delta_common14worktree_links20WorktreeLinkPositionEENCNvNtNtCs8hsSsqM5tuH_9delta_app18native_thread_view4pane28resolve_worktree_file_anchor0EB3Z_(&mut v20,&mut v18,a5);
    if v20 == -1 {
      v39 = 0;
      v51 = a11;
      if v11 == 2 {
        /* kuna: unstructured goto to label_100448830 */ panic!("kuna: unstructured goto to label_100448830");
      }
      /* kuna: unstructured goto to label_1004487e8 */ panic!("kuna: unstructured goto to label_1004487e8");
    }
    if *(*a3 as *mut i64) != 0 {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*((*a3 as i64 + 8) as *mut u64),*(*a3 as *mut i64),1);
    }
    *(*a3 as *mut i64) = v20;
    *((*a3 as i64 + 8) as *mut u64) = v62;
    *(a3[1] as *mut u64) = v63;
    *a4 = v64._0_16_;
    *(a4[1] as *mut u32) = v65;
    v39 = 1;
    v51 = a11;
    if v54 != 2 {
      /* kuna: unstructured goto to label_1004487e8 */ panic!("kuna: unstructured goto to label_1004487e8");
    }
// label_100448830:
    v49 = *v13;
  }
  else {
    v39 = v2 == 0xff;
    v20 = -1;
    v51 = a11;
    if v54 == 2 {
      /* kuna: unstructured goto to label_100448830 */ panic!("kuna: unstructured goto to label_100448830");
    }
// label_1004487e8:
    v42 = __RNvMs0_NtNtCs8hsSsqM5tuH_9delta_app18native_thread_view11pane_layoutNtB7_16NativeThreadView16reveal_file_pane(a1,v40,v13);
    v49 = *v13;
    if v42 != 0 {
      __RNvMs0_NtNtCs8hsSsqM5tuH_9delta_app18native_thread_view11pane_layoutNtB7_16NativeThreadView20persist_panel_layout(a1,v49);
      __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App6notify(v49,*(&mut v13[1] as *mut u32),*((v13 as i64 + 0xc) as *mut u32));
    }
  }
  v48 = 0x9ea52c65672c3a46 as *mut u64;
  v50 = 0x58e4a53c89d506e6 as *mut [u8; 16];
  if v55 & 1 == 0 {
    v8._0_16_ = __RNvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9EntityMap10read_inner(v49 + 0x28,*((a1 + 0x31a0) as *mut u32),*((a1 + 0x31a4) as *mut u32));
    if (SUB168(v8._0_16_,0) != 0 && ((**((SUB168(v8._0_16_,8) + 0x18) as *mut *mut *const ()))(&mut v19), CONCAT44(v161,v29) == -0x615ad39a98d3c5ba && CONCAT44(v160,v19) == 0x58e4a53c89d506e6)) {
      v51 = *((SUB168(v8._0_16_,0) + 400) as *mut u64);
      /* kuna: unstructured goto to label_100448898 */ panic!("kuna: unstructured goto to label_100448898");
    }
    /* kuna: unstructured goto to label_1004498e0 */ panic!("kuna: unstructured goto to label_1004498e0");
  }
// label_100448898:
  v16 = v161;
  v14 = v29;
  v47 = v21 as *mut u32;
  v55 = a1 + 0x31a0;
  v29 = v55 as u32; // branch-flip
  v15 = v29;
  v161 = (v55 >> 0x20) as u32;
  v17 = v161;
  v31 = v51;
  v29 = v14;
  v161 = v16;
  if v12 != 0 {
    v8._0_16_ = __RNvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9EntityMap10read_inner(v49 + 0x28,*((a1 + 0x31a0) as *mut u32),*((a1 + 0x31a4) as *mut u32));
    if (SUB168(v8._0_16_,0) != 0 && ((**((SUB168(v8._0_16_,8) + 0x18) as *mut *mut *const ()))(&mut v19), CONCAT44(v161,v29) == -0x615ad39a98d3c5ba && CONCAT44(v160,v19) == 0x58e4a53c89d506e6)) {
      __RNvMsm_Cs6GMvA002GQE_4paneNtB5_4Pane21loading_file_location(&mut v22,SUB168(v8._0_16_,0),v12,a12._4_4_);
      if CONCAT44(v66,v22) == 0 {
        *a0 = 3;
        if v59 != 0x2 {
          v40 = *v36;
          *v36 = v40 + -1;
          LORelease();
          if v40 != 1 { // branch-flip
            v40 = *v37;
            *v37 = v40 + -1;
            if v40 + -1 == 0 {
              /* kuna: unstructured goto to label_100449838 */ panic!("kuna: unstructured goto to label_100449838");
            }
// label_100448954:
            v40 = *v32;
            *v32 = v40 + -1;
            LORelease();
          }
          else {
            DataMemoryBarrier(2,1);
            __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtCs3D23YHuNlAj_7deltadb6client6ClientE9drop_slowBK_(&mut v36);
            v40 = *v37;
            *v37 = v40 + -1;
            if v40 + -1 != 0 {
              /* kuna: unstructured goto to label_100448954 */ panic!("kuna: unstructured goto to label_100448954");
            }
// label_100449838:
            __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcINtNtCs8Mbv00yxnRz_4core4cell7RefCellNtNtCs3D23YHuNlAj_7deltadb6client8TimelineEE9drop_slowB1i_(&mut v37);
            v40 = *v32;
            *v32 = v40 + -1;
            LORelease();
          }
          if v40 == 1 {
            DataMemoryBarrier(2,1);
            __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtCs3D23YHuNlAj_7deltadb9replicate12TypeRegistryE9drop_slowBK_(&mut v32);
          }
        }
        /* kuna: unstructured goto to label_100449864 */ panic!("kuna: unstructured goto to label_100449864");
      }
// label_100448a14:
      v46 = v68;
      v53 = v67;
      v8._0_16_ = __RNvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9EntityMap10read_inner(v49 + 0x28,*((a1 + 0x31a0) as *mut u32),*((a1 + 0x31a4) as *mut u32));
      if (SUB168(v8._0_16_,0) != 0 && ((**((SUB168(v8._0_16_,8) + 0x18) as *mut *mut *const ()))(&mut v19), CONCAT44(v161,v29) == -0x615ad39a98d3c5ba && CONCAT44(v160,v19) == 0x58e4a53c89d506e6)) {
        __RNvMsm_Cs6GMvA002GQE_4paneNtB5_4Pane15loading_file_at(&mut v23,SUB168(v8._0_16_,0),v53,v46);
        v8._0_16_ = __RNvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9EntityMap10read_inner(v49 + 0x28,*((a1 + 0x31a0) as *mut u32),*((a1 + 0x31a4) as *mut u32));
        v52 = SUB168(v8._0_16_,0);
        if (v52 != core::ptr::null_mut__ && ((**((SUB168(v8._0_16_,8) + 0x18) as *mut *mut *const ()))(&mut v19), CONCAT44(v161,v29) == -0x615ad39a98d3c5ba && CONCAT44(v160,v19) == 0x58e4a53c89d506e6)) {
          __RNvMsm_Cs6GMvA002GQE_4paneNtB5_4Pane14file_editor_at(&mut v24,v52,v53,v46);
          v6._8_8_ = v46 as u64;
          v6._0_8_ = v53 as u64;
          v25._0_8_ = v6 as [u8; 8];
          v46 = v21 as *mut [u8; 16];
          v8[0xf] = 0;
          v8._0_15_ = v21._1_15_;
          v21._0_16_ = v8._0_16_ << 8;
          v160 = ((v25 as u64) >> 0x20) as u32;
          v19 = v25 as u32;
          v163 = ((v21 as u64) >> 0x20) as u32;
          v162 = SUB84(v21,0);
          v29 = v15;
          v161 = v17;
          __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App20update_entity_erased(v49,v55,_pane::Panetext_input::TextInputproject_panel::ProjectPaneldiff_view::DiffViewthread_view::ThreadViewchanges_panel::ChangesPanellocal_turns::LocalTurnseditor6::Editorinline_terminal::emulator::InlineTerminaldiff_store::branch_base::BranchBaseModeldiff_store::thread_diff::ThreadDiffdelta_common::onboarding::LlmProviderOnboardingdelta_common::cloud_runner_session::CloudRunnerSessionpane::image_file::ImageViewerpane::loading_tab::LoadingTabthread_view::background_terminals::BackgroundTerminalsdelta_app::subagent_view::SubagentViewdelta_app::thread_upload::ThreadUploaddelta_app::feedback_modal::FeedbackModaldelta_app::native_thread_view::NativeThreadViewdelta_app::native_thread_view::SubthreadTabViewdelta_runner::thread_turns::ThreadTurnsthread::actor_cache::ActorCachedelta_app::auto_update::VersionStripdelta_app::cloud_session::CloudSessiondelta_app::repository_store::RepositoryStoredelta_app::workspace::Workspacedelta_app::native_thread_view::shell_warmer::ShellWarmerdelta_app::native_thread_view::branch_picker::WorktreeBranchPickerdelta_app::native_thread_view::worktree_menu::WorktreeMenudelta_app::native_thread_view::worktree_menu::CopyWorktreeMenudelta_app::native_thread_view::worktree_mounts::WorktreeMountsdelta_app::native_thread_view::interactive_shells::InteractiveShellsdelta_app::native_thread_view::git_worktree_picker::GitWorktreePickerdelta_app::titlebar::application_menu::ApplicationMenuui::components::context_menu::ContextMenu_,10,&mut v19,0x10950b360);
          if v21[0] & 1 == 0 {
            /* kuna: unstructured goto to label_1004498a0 */ panic!("kuna: unstructured goto to label_1004498a0");
          }
          v52 = 0x1 as *mut [u8; 16];
          /* kuna: unstructured goto to label_100448b34 */ panic!("kuna: unstructured goto to label_100448b34");
        }
      }
    }
// label_1004498e0:
    __RNvNtNtCsknDSj2gI8Pz_4gpui3app10entity_map18double_lease_panic(_readcore::cell::Cell_bool_ui::components::popover_menu::PopoverMenuHandle_ui::components::context_menu::ContextMenu_diff_store::DiffSelectiondiff_store::DiffSetpane::ReviewChangesStatuspane::FileDisplayOverridespane::Panetext_input::TextInputproject_panel::ProjectPaneldiff_view::DiffViewthread_view::ThreadViewchanges_panel::ChangesPanellocal_turns::LocalTurnseditor6::Editorinline_terminal::emulator::InlineTerminaldiff_store::branch_base::BranchBaseModeldiff_store::thread_diff::ThreadDiffdelta_common::onboarding::LlmProviderOnboardingdelta_common::cloud_runner_session::CloudRunnerSessionpane::image_file::ImageViewerpane::loading_tab::LoadingTabthread_view::background_terminals::BackgroundTerminalsdelta_app::subagent_view::SubagentViewdelta_app::thread_upload::ThreadUploaddelta_app::feedback_modal::FeedbackModaldelta_app::native_thread_view::NativeThreadViewdelta_app::native_thread_view::SubthreadTabViewdelta_runner::thread_turns::ThreadTurnsthread::actor_cache::ActorCachedelta_app::auto_update::VersionStripdelta_app::cloud_session::CloudSessiondelta_app::repository_store::RepositoryStoredelta_app::workspace::Workspacedelta_app::native_thread_view::shell_warmer::ShellWarmerdelta_app::native_thread_view::branch_picker::WorktreeBranchPickerdelta_app::native_thread_view::worktree_menu::WorktreeMenudelta_app::native_thread_view::worktree_menu::CopyWorktreeMenudelta_app::native_thread_view::worktree_mounts::WorktreeMountsdelta_app::native_thread_view::interactive_shells::InteractiveShellsdelta_app::native_thread_view::git_worktree_picker::GitWorktreePickerdelta_app::titlebar::application_menu::ApplicationMenuui::components::context_menu::ContextMenu_,4,_pane::Panetext_input::TextInputproject_panel::ProjectPaneldiff_view::DiffViewthread_view::ThreadViewchanges_panel::ChangesPanellocal_turns::LocalTurnseditor6::Editorinline_terminal::emulator::InlineTerminaldiff_store::branch_base::BranchBaseModeldiff_store::thread_diff::ThreadDiffdelta_common::onboarding::LlmProviderOnboardingdelta_common::cloud_runner_session::CloudRunnerSessionpane::image_file::ImageViewerpane::loading_tab::LoadingTabthread_view::background_terminals::BackgroundTerminalsdelta_app::subagent_view::SubagentViewdelta_app::thread_upload::ThreadUploaddelta_app::feedback_modal::FeedbackModaldelta_app::native_thread_view::NativeThreadViewdelta_app::native_thread_view::SubthreadTabViewdelta_runner::thread_turns::ThreadTurnsthread::actor_cache::ActorCachedelta_app::auto_update::VersionStripdelta_app::cloud_session::CloudSessiondelta_app::repository_store::RepositoryStoredelta_app::workspace::Workspacedelta_app::native_thread_view::shell_warmer::ShellWarmerdelta_app::native_thread_view::branch_picker::WorktreeBranchPickerdelta_app::native_thread_view::worktree_menu::WorktreeMenudelta_app::native_thread_view::worktree_menu::CopyWorktreeMenudelta_app::native_thread_view::worktree_mounts::WorktreeMountsdelta_app::native_thread_view::interactive_shells::InteractiveShellsdelta_app::native_thread_view::git_worktree_picker::GitWorktreePickerdelta_app::titlebar::application_menu::ApplicationMenuui::components::context_menu::ContextMenu_,10,0x109507858);
  }
  else {
    v8._0_16_ = __RNvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9EntityMap10read_inner(v49 + 0x28,*((a1 + 0x31a0) as *mut u32),*((a1 + 0x31a4) as *mut u32));
    v46 = SUB168(v8._0_16_,0);
    if (v46 == core::ptr::null_mut__ || ((**((SUB168(v8._0_16_,8) + 0x18) as *mut *mut *const ()))(&mut v19), CONCAT44(v161,v29) != -0x615ad39a98d3c5ba || CONCAT44(v160,v19) != 0x58e4a53c89d506e6)) {
      /* kuna: unstructured goto to label_1004498e0 */ panic!("kuna: unstructured goto to label_1004498e0");
    }
    if v2 != 0xff { // branch-flip
      v8._0_16_ = *(&mut a5[3] as *mut [u8; 16]);
      v165 = a5[5];
      v4._0_16_ = *(&mut a5[6] as *mut [u8; 16]);
      v166 = a5[8];
      v167 = a5[9];
      v164 = SUB164(v8._0_16_,0xc);
      v30 = SUB164(v8._0_16_,8);
      v163 = SUB164(v8._0_16_,4);
      v162 = SUB164(v8._0_16_,0);
      v160 = ((a5[1] as u64) >> 0x20) as u32;
      v19 = a5[1] as u32;
      v161 = ((a5[2] as u64) >> 0x20) as u32;
      v29 = a5[2] as u32;
    }
    else {
      v29 = CONCAT31(v29._1_3_,0xff);
    }
    __RNvMsm_Cs6GMvA002GQE_4paneNtB5_4Pane18file_open_location(&mut v22,v46,v31,a2,*((*a3 as i64 + 8) as *mut u64),*(a3[1] as *mut u64),&mut v19,v39);
    if v22 & 1 != 0 {
      /* kuna: unstructured goto to label_100448a14 */ panic!("kuna: unstructured goto to label_100448a14");
    }
    v52 = core::ptr::null_mut__;
    v23 = 0;
    v24 = 0;
// label_100448b34:
    v14 = v24;
    v44 = a8;
    v47 = &mut v23;
    v160 = v66;
    v19 = v22;
    v161 = ((v67 as u64) >> 0x20) as u32;
    v29 = v67 as u32;
    v163 = ((v68 as u64) >> 0x20) as u32;
    v162 = SUB84(v68,0);
    v4._8_8_ = v77 as u64;
    v4._0_8_ = v76;
    v165 = v75;
    v164 = v74;
    v30 = v24;
    v58 = a8;
    if (CONCAT44(v66,v22) == 1 && (v24 != 0)) {
      v46 = (v24 as u64) as *mut [u8; 16];
      if v24 == 0 {
        /* kuna: unstructured goto to label_100448e3c */ panic!("kuna: unstructured goto to label_100448e3c");
      }
      v26 = v67;
      v91 = v68;
      v53 = (v74 as u64) as *mut [u8; 16];
      v88 = v76 as *mut [u8; 16];
      v25._0_8_ = v75 as [u8; 8];
      v89 = v77;
      v47 = v6 as *mut u32;
      __RNvXs6_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(v6,v55);
      v149 = v40 as *mut [u8; 16];
      v21._0_8_ = &mut v26 as [u8; 8];
      v27 &= 0xffffff00;
      v160 = ((v21 as u64) >> 0x20) as u32;
      v19 = v21 as u32;
      v161 = ((v47 as u64) >> 0x20) as u32;
      v29 = v47 as u32;
      v163 = ((&mut v27 as u64) >> 0x20) as u32;
      v162 = SUB84(&mut v27,0);
      __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App20update_entity_erased(v49,v6,_pane::Panetext_input::TextInputproject_panel::ProjectPaneldiff_view::DiffViewthread_view::ThreadViewchanges_panel::ChangesPanellocal_turns::LocalTurnseditor6::Editorinline_terminal::emulator::InlineTerminaldiff_store::branch_base::BranchBaseModeldiff_store::thread_diff::ThreadDiffdelta_common::onboarding::LlmProviderOnboardingdelta_common::cloud_runner_session::CloudRunnerSessionpane::image_file::ImageViewerpane::loading_tab::LoadingTabthread_view::background_terminals::BackgroundTerminalsdelta_app::subagent_view::SubagentViewdelta_app::thread_upload::ThreadUploaddelta_app::feedback_modal::FeedbackModaldelta_app::native_thread_view::NativeThreadViewdelta_app::native_thread_view::SubthreadTabViewdelta_runner::thread_turns::ThreadTurnsthread::actor_cache::ActorCachedelta_app::auto_update::VersionStripdelta_app::cloud_session::CloudSessiondelta_app::repository_store::RepositoryStoredelta_app::workspace::Workspacedelta_app::native_thread_view::shell_warmer::ShellWarmerdelta_app::native_thread_view::branch_picker::WorktreeBranchPickerdelta_app::native_thread_view::worktree_menu::WorktreeMenudelta_app::native_thread_view::worktree_menu::CopyWorktreeMenudelta_app::native_thread_view::worktree_mounts::WorktreeMountsdelta_app::native_thread_view::interactive_shells::InteractiveShellsdelta_app::native_thread_view::git_worktree_picker::GitWorktreePickerdelta_app::titlebar::application_menu::ApplicationMenuui::components::context_menu::ContextMenu_,10,&mut v19,0x10950b388);
      if v27 & 1 == 0 {
        /* kuna: unstructured goto to label_1004498a0 */ panic!("kuna: unstructured goto to label_1004498a0");
      }
      v48 = (v54 as u64) as *mut u64;
      if *(*a4 as *mut i32) != 2 {
        v21._0_16_ = *a4;
        v150 = *(a4[1] as *mut u32);
        v78 = ((v21 as u64) >> 0x20) as u32;
        v27 = v21 as u32;
        v80 = ((v44 as u64) >> 0x20) as u32;
        v79 = v44 as u32;
        v28 = 0;
        v160 = ((&mut v27 as u64) >> 0x20) as u32;
        v19 = &mut v27 as u32;
        v161 = ((v6 as u64) >> 0x20) as u32;
        v29 = v6 as u32;
        v163 = ((&mut v28 as u64) >> 0x20) as u32;
        v162 = SUB84(&mut v28,0);
        __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App20update_entity_erased(v49,v6,_pane::Panetext_input::TextInputproject_panel::ProjectPaneldiff_view::DiffViewthread_view::ThreadViewchanges_panel::ChangesPanellocal_turns::LocalTurnseditor6::Editorinline_terminal::emulator::InlineTerminaldiff_store::branch_base::BranchBaseModeldiff_store::thread_diff::ThreadDiffdelta_common::onboarding::LlmProviderOnboardingdelta_common::cloud_runner_session::CloudRunnerSessionpane::image_file::ImageViewerpane::loading_tab::LoadingTabthread_view::background_terminals::BackgroundTerminalsdelta_app::subagent_view::SubagentViewdelta_app::thread_upload::ThreadUploaddelta_app::feedback_modal::FeedbackModaldelta_app::native_thread_view::NativeThreadViewdelta_app::native_thread_view::SubthreadTabViewdelta_runner::thread_turns::ThreadTurnsthread::actor_cache::ActorCachedelta_app::auto_update::VersionStripdelta_app::cloud_session::CloudSessiondelta_app::repository_store::RepositoryStoredelta_app::workspace::Workspacedelta_app::native_thread_view::shell_warmer::ShellWarmerdelta_app::native_thread_view::branch_picker::WorktreeBranchPickerdelta_app::native_thread_view::worktree_menu::WorktreeMenudelta_app::native_thread_view::worktree_menu::CopyWorktreeMenudelta_app::native_thread_view::worktree_mounts::WorktreeMountsdelta_app::native_thread_view::interactive_shells::InteractiveShellsdelta_app::native_thread_view::git_worktree_picker::GitWorktreePickerdelta_app::titlebar::application_menu::ApplicationMenuui::components::context_menu::ContextMenu_,10,&mut v19,0x10950b3b0);
        if v28 & 1 == 0 {
          /* kuna: unstructured goto to label_1004498a0 */ panic!("kuna: unstructured goto to label_1004498a0");
        }
      }
      if v54 != 2 {
        v8._0_16_ = __RNvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9EntityMap10read_inner(v49 + 0x28,v46,v53);
        if (SUB168(v8._0_16_,0) == 0 || ((**((SUB168(v8._0_16_,8) + 0x18) as *mut *mut *const ()))(&mut v19), CONCAT44(v161,v29) != -0xc1040e2e837e64d || CONCAT44(v160,v19) != 0x752fbe3d67108bf1)) {
          __RNvNtNtCsknDSj2gI8Pz_4gpui3app10entity_map18double_lease_panic(_readcore::cell::Cell_bool_ui::components::popover_menu::PopoverMenuHandle_ui::components::context_menu::ContextMenu_diff_store::DiffSelectiondiff_store::DiffSetpane::ReviewChangesStatuspane::FileDisplayOverridespane::Panetext_input::TextInputproject_panel::ProjectPaneldiff_view::DiffViewthread_view::ThreadViewchanges_panel::ChangesPanellocal_turns::LocalTurnseditor6::Editorinline_terminal::emulator::InlineTerminaldiff_store::branch_base::BranchBaseModeldiff_store::thread_diff::ThreadDiffdelta_common::onboarding::LlmProviderOnboardingdelta_common::cloud_runner_session::CloudRunnerSessionpane::image_file::ImageViewerpane::loading_tab::LoadingTabthread_view::background_terminals::BackgroundTerminalsdelta_app::subagent_view::SubagentViewdelta_app::thread_upload::ThreadUploaddelta_app::feedback_modal::FeedbackModaldelta_app::native_thread_view::NativeThreadViewdelta_app::native_thread_view::SubthreadTabViewdelta_runner::thread_turns::ThreadTurnsthread::actor_cache::ActorCachedelta_app::auto_update::VersionStripdelta_app::cloud_session::CloudSessiondelta_app::repository_store::RepositoryStoredelta_app::workspace::Workspacedelta_app::native_thread_view::shell_warmer::ShellWarmerdelta_app::native_thread_view::branch_picker::WorktreeBranchPickerdelta_app::native_thread_view::worktree_menu::WorktreeMenudelta_app::native_thread_view::worktree_menu::CopyWorktreeMenudelta_app::native_thread_view::worktree_mounts::WorktreeMountsdelta_app::native_thread_view::interactive_shells::InteractiveShellsdelta_app::native_thread_view::git_worktree_picker::GitWorktreePickerdelta_app::titlebar::application_menu::ApplicationMenuui::components::context_menu::ContextMenu_,4,_editor6::Editorinline_terminal::emulator::InlineTerminaldiff_store::branch_base::BranchBaseModeldiff_store::thread_diff::ThreadDiffdelta_common::onboarding::LlmProviderOnboardingdelta_common::cloud_runner_session::CloudRunnerSessionpane::image_file::ImageViewerpane::loading_tab::LoadingTabthread_view::background_terminals::BackgroundTerminalsdelta_app::subagent_view::SubagentViewdelta_app::thread_upload::ThreadUploaddelta_app::feedback_modal::FeedbackModaldelta_app::native_thread_view::NativeThreadViewdelta_app::native_thread_view::SubthreadTabViewdelta_runner::thread_turns::ThreadTurnsthread::actor_cache::ActorCachedelta_app::auto_update::VersionStripdelta_app::cloud_session::CloudSessiondelta_app::repository_store::RepositoryStoredelta_app::workspace::Workspacedelta_app::native_thread_view::shell_warmer::ShellWarmerdelta_app::native_thread_view::branch_picker::WorktreeBranchPickerdelta_app::native_thread_view::worktree_menu::WorktreeMenudelta_app::native_thread_view::worktree_menu::CopyWorktreeMenudelta_app::native_thread_view::worktree_mounts::WorktreeMountsdelta_app::native_thread_view::interactive_shells::InteractiveShellsdelta_app::native_thread_view::git_worktree_picker::GitWorktreePickerdelta_app::titlebar::application_menu::ApplicationMenuui::components::context_menu::ContextMenu_,0xf,0x109507858); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
        }
        __RNvXsg_CsjU9zNRQX3kr_7editor6NtB5_6EditorNtNtCsknDSj2gI8Pz_4gpui6window9Focusable12focus_handle(&mut v19,SUB168(v8._0_16_,0),v49);
        __RNvMs6_NtCsknDSj2gI8Pz_4gpui6windowNtB5_11FocusHandle5focus(&mut v19,v40,v49);
        __RNvXsa_NtCsknDSj2gI8Pz_4gpui6windowNtB5_11FocusHandleNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(&mut v19);
        v40 = *(CONCAT44(v161,v29) as *mut i64);
        *(CONCAT44(v161,v29) as *mut i64) = v40 + -1;
        LORelease();
        if v40 == 1 {
          DataMemoryBarrier(2,1);
          __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtCs62MBXlXKZmx_8lock_api6rwlock6RwLockNtNtCs4pkbhdAeDpO_11parking_lot10raw_rwlock9RawRwLockINtNtCsbVEi6q7nGrQ_7slotmap5basic7SlotMapNtNtCsknDSj2gI8Pz_4gpui6window7FocusIdNtB2U_8FocusRefEEE9drop_slowB2W_(&mut v29);
        }
        v8._0_16_ = *a3;
        v161 = SUB164(v8._0_16_,0xc);
        v29 = SUB164(v8._0_16_,8);
        v160 = SUB164(v8._0_16_,4);
        v19 = SUB164(v8._0_16_,0);
        v163 = ((*(a3[1] as *mut u64) as u64) >> 0x20) as u32;
        v162 = *(a3[1] as *mut u64) as u32;
        __RNvMs0_NtNtCs8hsSsqM5tuH_9delta_app18native_thread_view4paneNtB7_16NativeThreadView30record_navigation_history_item(a1,a2,&mut v19,v13);
      }
      *(&mut a0[2] as *mut [u8; 16]) = v25._0_16_;
      a0[4] = v89 as u64;
      *a0 = 0;
      *(&mut a0[1] as *mut u32) = v14;
      *((a0 as i64 + 0xc) as *mut u32) = v74;
      __RNvXs7_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(v6);
      if v6._8_8_ != -1 {
        v40 = *((v6._8_8_ + 8) as *mut i64);
        *((v6._8_8_ + 8) as *mut i64) = v40 + -1;
        LORelease();
        if v40 == 1 {
          DataMemoryBarrier(2,1);
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v6._8_8_,0x50,8);
        }
      }
// label_100449290:
      if v23 != 0 {
        __RNvXs7_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(&mut v23);
        v40 = CONCAT44(v71,v70);
        if v40 != -1 {
          v49 = *((v40 + 8) as *mut i64);
          *((v40 + 8) as *mut i64) = v49 + -1;
          LORelease();
          if v49 == 1 {
            DataMemoryBarrier(2,1);
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v40,0x50,8);
          }
        }
      }
      if v59 != 0x2 {
        v40 = *v36;
        *v36 = v40 + -1;
        LORelease();
        if v40 != 1 { // branch-flip
          v40 = *v37;
          *v37 = v40 + -1;
          if v40 + -1 == 0 {
            /* kuna: unstructured goto to label_1004497f8 */ panic!("kuna: unstructured goto to label_1004497f8");
          }
// label_100449308:
          v40 = *v32;
          *v32 = v40 + -1;
          LORelease();
        }
        else {
          DataMemoryBarrier(2,1);
          __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtCs3D23YHuNlAj_7deltadb6client6ClientE9drop_slowBK_(&mut v36);
          v40 = *v37;
          *v37 = v40 + -1;
          if v40 + -1 != 0 {
            /* kuna: unstructured goto to label_100449308 */ panic!("kuna: unstructured goto to label_100449308");
          }
// label_1004497f8:
          __RNvMs6_NtCshxvaOLs88l5_5alloc2rcINtB5_2RcINtNtCs8Mbv00yxnRz_4core4cell7RefCellNtNtCs3D23YHuNlAj_7deltadb6client8TimelineEE9drop_slowB1i_(&mut v37);
          v40 = *v32;
          *v32 = v40 + -1;
          LORelease();
        }
        if v40 == 1 {
          DataMemoryBarrier(2,1);
          __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtCs3D23YHuNlAj_7deltadb9replicate12TypeRegistryE9drop_slowBK_(&mut v32);
        }
      }
      if v54 != 2 {
        return;
      }
// label_100449864:
      v40 = *(*a3 as *mut i64);
      if v40 == 0 {
        return;
      }
      v49 = *((*a3 as i64 + 8) as *mut i64);
      v51 = 1;
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v49,v40,v51); // return-dupe
      return;
    }
    if (v24 != 0 && (__RNvXs7_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(&mut v30), v165 != -1)) {
      v56 = *((v165 + 8) as *mut i64);
      *((v165 + 8) as *mut i64) = v56 + -1;
      LORelease();
      if v56 == 1 {
        DataMemoryBarrier(2,1);
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v165,0x50,8);
      }
    }
// label_100448e3c:
    if v52 as i32 != 0 {
      v8._0_16_ = __RNvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9EntityMap10read_inner(v49 + 0x28,*((a1 + 0x31a0) as *mut u32),*((a1 + 0x31a4) as *mut u32));
      v52 = SUB168(v8._0_16_,0);
      if v52 != core::ptr::null_mut__ {
        (**((SUB168(v8._0_16_,8) + 0x18) as *mut *mut *const ()))(v6);
        if v6._8_8_ == -0x615ad39a98d3c5ba && v6._0_8_ == 0x58e4a53c89d506e6 {
          __RNvMs3_NtCs6GMvA002GQE_4pane10image_fileNtB7_4Pane14image_focus_at(&mut v19,v52,v67,v68);
          v46 = v67;
          if v30 as u8 != 0x2 {
            v6._4_4_ = v160;
            v6._0_4_ = v19;
            v6._8_4_ = v29;
            v6._12_4_ = v161;
            v7._4_4_ = v163;
            v7._0_4_ = v162;
            v7._8_4_ = v30;
            v7._12_4_ = v164;
            v149 = v68;
            v21._0_8_ = v67 as [u8; 8];
            v88 = v40 as *mut [u8; 16];
            v25._0_8_ = v21 as [u8; 8];
            v27 &= 0xffffff00;
            v160 = ((v25 as u64) >> 0x20) as u32;
            v19 = v25 as u32;
            v163 = ((&mut v27 as u64) >> 0x20) as u32;
            v162 = SUB84(&mut v27,0);
            v29 = v15;
            v161 = v17;
            __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App20update_entity_erased(v49,v55,_pane::Panetext_input::TextInputproject_panel::ProjectPaneldiff_view::DiffViewthread_view::ThreadViewchanges_panel::ChangesPanellocal_turns::LocalTurnseditor6::Editorinline_terminal::emulator::InlineTerminaldiff_store::branch_base::BranchBaseModeldiff_store::thread_diff::ThreadDiffdelta_common::onboarding::LlmProviderOnboardingdelta_common::cloud_runner_session::CloudRunnerSessionpane::image_file::ImageViewerpane::loading_tab::LoadingTabthread_view::background_terminals::BackgroundTerminalsdelta_app::subagent_view::SubagentViewdelta_app::thread_upload::ThreadUploaddelta_app::feedback_modal::FeedbackModaldelta_app::native_thread_view::NativeThreadViewdelta_app::native_thread_view::SubthreadTabViewdelta_runner::thread_turns::ThreadTurnsthread::actor_cache::ActorCachedelta_app::auto_update::VersionStripdelta_app::cloud_session::CloudSessiondelta_app::repository_store::RepositoryStoredelta_app::workspace::Workspacedelta_app::native_thread_view::shell_warmer::ShellWarmerdelta_app::native_thread_view::branch_picker::WorktreeBranchPickerdelta_app::native_thread_view::worktree_menu::WorktreeMenudelta_app::native_thread_view::worktree_menu::CopyWorktreeMenudelta_app::native_thread_view::worktree_mounts::WorktreeMountsdelta_app::native_thread_view::interactive_shells::InteractiveShellsdelta_app::native_thread_view::git_worktree_picker::GitWorktreePickerdelta_app::titlebar::application_menu::ApplicationMenuui::components::context_menu::ContextMenu_,10,&mut v19,0x10950b3d8);
            v53 = v68;
            if v27 & 1 == 0 {
              /* kuna: unstructured goto to label_1004498a0 */ panic!("kuna: unstructured goto to label_1004498a0");
            }
            if v54 != 2 {
              __RNvMs6_NtCsknDSj2gI8Pz_4gpui6windowNtB5_11FocusHandle5focus(v6,v40,v49);
              v8._0_16_ = *a3;
              v161 = SUB164(v8._0_16_,0xc);
              v29 = SUB164(v8._0_16_,8);
              v160 = SUB164(v8._0_16_,4);
              v19 = SUB164(v8._0_16_,0);
              v163 = ((*(a3[1] as *mut u64) as u64) >> 0x20) as u32;
              v162 = *(a3[1] as *mut u64) as u32;
              __RNvMs0_NtNtCs8hsSsqM5tuH_9delta_app18native_thread_view4paneNtB7_16NativeThreadView30record_navigation_history_item(a1,a2,&mut v19,v13);
              __RNvMs0_NtNtCs8hsSsqM5tuH_9delta_app18native_thread_view4paneNtB7_16NativeThreadView26publish_active_pane_cursor(a1,v13);
            }
            *a0 = 1;
            __RNvXsa_NtCsknDSj2gI8Pz_4gpui6windowNtB5_11FocusHandleNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(v6);
            v40 = *(v6._8_8_ as *mut i64);
            *(v6._8_8_ as *mut i64) = v40 + -1;
            LORelease();
            if v40 == 1 {
              DataMemoryBarrier(2,1);
              __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtCs62MBXlXKZmx_8lock_api6rwlock6RwLockNtNtCs4pkbhdAeDpO_11parking_lot10raw_rwlock9RawRwLockINtNtCsbVEi6q7nGrQ_7slotmap5basic7SlotMapNtNtCsknDSj2gI8Pz_4gpui6window7FocusIdNtB2U_8FocusRefEEE9drop_slowB2W_(v6 as u64 | 8);
            }
            /* kuna: unstructured goto to label_100449290 */ panic!("kuna: unstructured goto to label_100449290");
          }
          /* kuna: unstructured goto to label_100448eac */ panic!("kuna: unstructured goto to label_100448eac");
        }
      }
      /* kuna: unstructured goto to label_1004498e0 */ panic!("kuna: unstructured goto to label_1004498e0");
    }
// label_100448eac:
    v53 = a2; // branch-flip
    v52 = a3;
    if v23 != 0 {
      v27 = v23;
      v79 = v70;
      v78 = v69;
      v80 = v71;
      v3._4_12_ = v73._0_12_;
      v3._0_4_ = v72;
    }
    else {
      v88 = a2;
      v25._0_8_ = &mut v31 as [u8; 8];
      v19 = 0;
      v6._8_8_ = v55;
      v6._0_8_ = v25 as u64;
      v7._0_8_ = &mut v19 as u64;
      v89 = a3;
      __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App20update_entity_erased(v49,v55,_pane::Panetext_input::TextInputproject_panel::ProjectPaneldiff_view::DiffViewthread_view::ThreadViewchanges_panel::ChangesPanellocal_turns::LocalTurnseditor6::Editorinline_terminal::emulator::InlineTerminaldiff_store::branch_base::BranchBaseModeldiff_store::thread_diff::ThreadDiffdelta_common::onboarding::LlmProviderOnboardingdelta_common::cloud_runner_session::CloudRunnerSessionpane::image_file::ImageViewerpane::loading_tab::LoadingTabthread_view::background_terminals::BackgroundTerminalsdelta_app::subagent_view::SubagentViewdelta_app::thread_upload::ThreadUploaddelta_app::feedback_modal::FeedbackModaldelta_app::native_thread_view::NativeThreadViewdelta_app::native_thread_view::SubthreadTabViewdelta_runner::thread_turns::ThreadTurnsthread::actor_cache::ActorCachedelta_app::auto_update::VersionStripdelta_app::cloud_session::CloudSessiondelta_app::repository_store::RepositoryStoredelta_app::workspace::Workspacedelta_app::native_thread_view::shell_warmer::ShellWarmerdelta_app::native_thread_view::branch_picker::WorktreeBranchPickerdelta_app::native_thread_view::worktree_menu::WorktreeMenudelta_app::native_thread_view::worktree_menu::CopyWorktreeMenudelta_app::native_thread_view::worktree_mounts::WorktreeMountsdelta_app::native_thread_view::interactive_shells::InteractiveShellsdelta_app::native_thread_view::git_worktree_picker::GitWorktreePickerdelta_app::titlebar::application_menu::ApplicationMenuui::components::context_menu::ContextMenu_,10,v6,0x10950ae88);
      if v19 == 0 {
        /* kuna: unstructured goto to label_1004498a0 */ panic!("kuna: unstructured goto to label_1004498a0");
      }
      v27 = v19;
      v79 = v29;
      v78 = v160;
      v80 = v161;
      v3._4_4_ = v163;
      v3._0_4_ = v162;
      v3._8_4_ = v30;
      v3._12_4_ = v164;
    }
    v82._0_12_ = SUB1612(v3._0_16_,4);
    v81 = SUB164(v3._0_16_,0);
    v8._0_16_ = __RNvMs0_NtCsbUEgOCc5a7I_12futures_util9abortableNtB5_11AbortHandle8new_pair();
    v44 = SUB168(v8._0_16_,8);
    v6._8_8_ = &mut v18 as u64;
    v6._0_8_ = SUB168(v8._0_16_,0);
    v9[0xf] = 0;
    v9._0_15_ = v25._1_15_;
    v25._0_16_ = v9._0_16_ << 8;
    v160 = ((v6 as u64) >> 0x20) as u32;
    v19 = v6 as u32;
    v161 = ((&mut v27 as u64) >> 0x20) as u32;
    v29 = &mut v27 as u32;
    v163 = ((v25 as u64) >> 0x20) as u32;
    v162 = SUB84(v25,0);
    __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App20update_entity_erased(v49,&mut v27,_pane::loading_tab::LoadingTabthread_view::background_terminals::BackgroundTerminalsdelta_app::subagent_view::SubagentViewdelta_app::thread_upload::ThreadUploaddelta_app::feedback_modal::FeedbackModaldelta_app::native_thread_view::NativeThreadViewdelta_app::native_thread_view::SubthreadTabViewdelta_runner::thread_turns::ThreadTurnsthread::actor_cache::ActorCachedelta_app::auto_update::VersionStripdelta_app::cloud_session::CloudSessiondelta_app::repository_store::RepositoryStoredelta_app::workspace::Workspacedelta_app::native_thread_view::shell_warmer::ShellWarmerdelta_app::native_thread_view::branch_picker::WorktreeBranchPickerdelta_app::native_thread_view::worktree_menu::WorktreeMenudelta_app::native_thread_view::worktree_menu::CopyWorktreeMenudelta_app::native_thread_view::worktree_mounts::WorktreeMountsdelta_app::native_thread_view::interactive_shells::InteractiveShellsdelta_app::native_thread_view::git_worktree_picker::GitWorktreePickerdelta_app::titlebar::application_menu::ApplicationMenuui::components::context_menu::ContextMenu_,0x1d,&mut v19,0x10950d840);
    v46 = v44;
    if v25[0] & 1 == 0 {
// label_1004498a0:
      __RNvNtCs8Mbv00yxnRz_4core6option13unwrap_failed(0x10950a9e8);
      a2 = v53;
      /* kuna: unstructured goto to label_1004498ac */ panic!("kuna: unstructured goto to label_1004498ac");
    }
    if v6._0_8_ as *mut i64 != core::ptr::null_mut__ {
      v56 = *(v6._0_8_ as *mut i64);
      *(v6._0_8_ as *mut i64) = v56 + -1;
      LORelease();
      if v56 == 1 {
        DataMemoryBarrier(2,1);
        __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtCsbUEgOCc5a7I_12futures_util9abortable10AbortInnerE9drop_slowCs6GMvA002GQE_4pane(v6);
      }
    }
    v8._0_16_ = __RNvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9EntityMap10read_inner(v49 + 0x28,*((a1 + 0x31a0) as *mut u32),*((a1 + 0x31a4) as *mut u32));
    if (SUB168(v8._0_16_,0) == 0 || ((**((SUB168(v8._0_16_,8) + 0x18) as *mut *mut *const ()))(&mut v19), CONCAT44(v161,v29) != -0x615ad39a98d3c5ba || CONCAT44(v160,v19) != 0x58e4a53c89d506e6)) {
      /* kuna: unstructured goto to label_1004498e0 */ panic!("kuna: unstructured goto to label_1004498e0");
    }
    __RNvMsm_Cs6GMvA002GQE_4paneNtB5_4Pane21loading_file_location(&mut v28,SUB168(v8._0_16_,0),v27,v78);
    v57 = v44;
    if CONCAT71(v83,v28) != 1 { // branch-flip
      if v54 != 2 {
        /* kuna: unstructured goto to label_1004490c0 */ panic!("kuna: unstructured goto to label_1004490c0");
      }
    }
    else {
      v25._0_16_ = v84._0_16_;
      if v54 != 2 {
        v6._8_8_ = v40;
        v6._0_8_ = v25 as u64;
        v10[0xf] = 0;
        v10._0_15_ = v21._1_15_;
        v21._0_16_ = v10._0_16_ << 8;
        v160 = ((v6 as u64) >> 0x20) as u32;
        v19 = v6 as u32;
        v163 = ((v21 as u64) >> 0x20) as u32;
        v162 = SUB84(v21,0);
        v29 = v15;
        v161 = v17;
        __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App20update_entity_erased(v49,v55,_pane::Panetext_input::TextInputproject_panel::ProjectPaneldiff_view::DiffViewthread_view::ThreadViewchanges_panel::ChangesPanellocal_turns::LocalTurnseditor6::Editorinline_terminal::emulator::InlineTerminaldiff_store::branch_base::BranchBaseModeldiff_store::thread_diff::ThreadDiffdelta_common::onboarding::LlmProviderOnboardingdelta_common::cloud_runner_session::CloudRunnerSessionpane::image_file::ImageViewerpane::loading_tab::LoadingTabthread_view::background_terminals::BackgroundTerminalsdelta_app::subagent_view::SubagentViewdelta_app::thread_upload::ThreadUploaddelta_app::feedback_modal::FeedbackModaldelta_app::native_thread_view::NativeThreadViewdelta_app::native_thread_view::SubthreadTabViewdelta_runner::thread_turns::ThreadTurnsthread::actor_cache::ActorCachedelta_app::auto_update::VersionStripdelta_app::cloud_session::CloudSessiondelta_app::repository_store::RepositoryStoredelta_app::workspace::Workspacedelta_app::native_thread_view::shell_warmer::ShellWarmerdelta_app::native_thread_view::branch_picker::WorktreeBranchPickerdelta_app::native_thread_view::worktree_menu::WorktreeMenudelta_app::native_thread_view::worktree_menu::CopyWorktreeMenudelta_app::native_thread_view::worktree_mounts::WorktreeMountsdelta_app::native_thread_view::interactive_shells::InteractiveShellsdelta_app::native_thread_view::git_worktree_picker::GitWorktreePickerdelta_app::titlebar::application_menu::ApplicationMenuui::components::context_menu::ContextMenu_,10,&mut v19,0x10950b400);
        v46 = v21 as *mut [u8; 16];
        if v21[0] & 1 == 0 {
          /* kuna: unstructured goto to label_1004498a0 */ panic!("kuna: unstructured goto to label_1004498a0");
        }
// label_1004490c0:
        v8._0_16_ = __RNvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9EntityMap10read_inner(v49 + 0x28,v27,v78);
        if (SUB168(v8._0_16_,0) == 0 || ((**((SUB168(v8._0_16_,8) + 0x18) as *mut *mut *const ()))(&mut v19), CONCAT44(v161,v29) != -0xca58544660c4f9 || CONCAT44(v160,v19) != 0x230aacb6a52ee843)) {
          /* kuna: unstructured goto to label_100449928 */ panic!("kuna: unstructured goto to label_100449928");
        }
        __RNvXs0_NtCs6GMvA002GQE_4pane11loading_tabNtB5_10LoadingTabNtNtCsknDSj2gI8Pz_4gpui6window9Focusable12focus_handle(&mut v19,SUB168(v8._0_16_,0),v49);
        __RNvMs6_NtCsknDSj2gI8Pz_4gpui6windowNtB5_11FocusHandle5focus(&mut v19,v40,v49);
        __RNvXsa_NtCsknDSj2gI8Pz_4gpui6windowNtB5_11FocusHandleNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(&mut v19);
        v56 = *(CONCAT44(v161,v29) as *mut i64);
        *(CONCAT44(v161,v29) as *mut i64) = v56 + -1;
        LORelease();
        if v56 == 1 {
          DataMemoryBarrier(2,1);
          __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtCs62MBXlXKZmx_8lock_api6rwlock6RwLockNtNtCs4pkbhdAeDpO_11parking_lot10raw_rwlock9RawRwLockINtNtCsbVEi6q7nGrQ_7slotmap5basic7SlotMapNtNtCsknDSj2gI8Pz_4gpui6window7FocusIdNtB2U_8FocusRefEEE9drop_slowB2W_(&mut v29);
        }
      }
    }
    v55 = v54 as u64;
    v48 = &mut v33;
    __RNvMs5_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntity9downgrade(&mut v34,&mut v27);
    __RNvXsE_Csd3o7nXBhynO_6threadNtB5_6ThreadNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(v25,a1);
    __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v26,a3);
    if v2 != 0xff {
      v100 = *((a5 as i64 + 0x41) as *mut u64);
      v101 = *((a5 as i64 + 0x49) as *mut u64);
      v102 = *((a5 as i64 + 0x51) as *mut u64);
      v103 = *((a5 as i64 + 0x59) as *mut u64);
      v104 = *((a5 as i64 + 0x61) as *mut u64);
      v105 = *((a5 as i64 + 0x69) as *mut u64) as [u8; 7];
      v108 = a5[0xf];
      v107 = ((a5[0xe] as u64) >> 8) as [u8; 7];
      v106 = a5[0xe] as u8;
      v33 = *((a5 as i64 + 1) as *mut u64);
      v93 = *((a5 as i64 + 9) as *mut u64);
      v94 = *((a5 as i64 + 0x11) as *mut u64);
      v95 = *((a5 as i64 + 0x19) as *mut u64);
      v96 = *((a5 as i64 + 0x21) as *mut u64);
      v97 = *((a5 as i64 + 0x29) as *mut u64);
      v98 = *((a5 as i64 + 0x31) as *mut u64);
      v99 = *((a5 as i64 + 0x39) as *mut u64);
    }
    v109._0_16_ = *a4;
    v110 = *(a4[1] as *mut u32);
    if a7 & 1 == 0 {
      v111 = dat_10950a940;
      v112 = dat_10950a948;
      v113 = dat_10950a950;
      v114 = dat_10950a958;
      /* kuna: unstructured goto to label_1004494c0 */ panic!("kuna: unstructured goto to label_1004494c0");
    }
    v8._0_16_ = __RNvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9EntityMap10read_inner(v49 + 0x28,*((a1 + 0x32c0) as *mut u32),*((a1 + 0x32c4) as *mut u32));
    if (SUB168(v8._0_16_,0) != 0 && ((**((SUB168(v8._0_16_,8) + 0x18) as *mut *mut *const ()))(&mut v19), CONCAT44(v161,v29) == 0x2f5ef3221bcf1518 && CONCAT44(v160,v19) == 0x71717512d01fabd2)) {
      __RNvMs3_NtNtCs8hsSsqM5tuH_9delta_app18native_thread_view15worktree_mountsNtB5_14WorktreeMounts18worktree_summaries(&mut v19,SUB168(v8._0_16_,0),v49);
      v53 = CONCAT44(v161,v29) as *mut [u8; 16];
      v47 = CONCAT44(v160,v19) as *mut u32;
      v56 = CONCAT44(v163,v162);
      v50 = &mut v53[v56 * 5];
      v6._0_16_ = dat_10953cfe8;
      v7._8_8_ = dat_10953d000;
      v7._0_8_ = dat_10953cff8;
      if v56 != 0 {
        /* kuna: unstructured goto to label_1004498c4 */ panic!("kuna: unstructured goto to label_1004498c4");
      }
      loop {
        v160 = ((v53 as u64) >> 0x20) as u32;
        v19 = v53 as u32;
        v163 = ((v47 as u64) >> 0x20) as u32;
        v162 = SUB84(v47,0);
        v164 = ((v50 as u64) >> 0x20) as u32;
        v30 = v50 as u32;
        v29 = v19;
        v161 = v160;
        __RINvXs4_NtNtCshxvaOLs88l5_5alloc3vec9into_iterINtB6_8IntoIterNtNtNtCs8hsSsqM5tuH_9delta_app18native_thread_view15worktree_mounts21ThreadWorktreeSummaryENtNtNtNtCs8Mbv00yxnRz_4core4iter6traits8iterator8Iterator4folduNCINvNtNtB2w_8adapters3map8map_foldBX_TNtNtCs3D23YHuNlAj_7deltadb8worktree13WorktreeLabelNtNtBa_6string6StringEuNCNvMs0_NtB11_4paneNtB11_16NativeThreadView18open_worktree_filesa_0NCINvNvB2q_8for_each4callB43_NCINvXs1i_NtCs3fRkGY2FHAU_9hashbrown3mapINtB6X_7HashMapB44_B4S_INtNtB2y_4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEEINtNtB2u_7collect6ExtendB43_E6extendINtB3w_3MapBI_B5f_EE0E0E0EB13_(&mut v19,v6);
        v111 = v6._0_8_;
        v112 = v6._8_8_;
        v113 = v7._0_8_;
        v114 = v7._8_8_;
// label_1004494c0:
        v115 = *(*a2 as *mut u64);
        v116 = *(&mut (*a2)[8] as *mut u64);
        v47 = ((v2 != 0xff) as u64) as *mut u32;
        v39 = v55 as i32 != 2;
        v50 = (v39 as u64) as *mut [u8; 16];
        v117 = *(*a3 as *mut u64);
        v118 = *((*a3 as i64 + 8) as *mut u64);
        v119 = *(a3[1] as *mut u64);
        v138 = a5[8];
        v139 = a5[9];
        v140 = a5[10];
        v141 = a5[0xb];
        v142 = a5[0xc];
        v143 = a5[0xd];
        v144 = a5[0xe];
        v145 = a5[0xf];
        v130 = *a5;
        v131 = a5[1];
        v132 = a5[2];
        v133 = a5[3];
        v134 = a5[4];
        v135 = a5[5];
        v136 = a5[6];
        v137 = a5[7];
        memcpy(v6,v25,0x1420);
        v124 = v18;
        v125 = v60;
        v126 = v61;
        v127 = v36;
        v128 = v37;
        v129 = v32;
        v120 = v26;
        v121 = v91;
        v123._0_16_ = *v58;
        v122 = v92;
        v56 = v13[1];
        v52 = v13[2] as *mut [u8; 16];
        if (v52 != 0xffffffffffffffff as *mut [u8; 16] && (v1 = (*v52 as i64 + 8) as *mut i64, v41 = *v1, *v1 = v41 + 1, v41 < 0)) {
          (*(SoftwareBreakpoint(1,0x100449950) as *mut *const ()))(); // jump-as-call, return-dupe
          return;
        }
        memcpy(v35,v6,0x1518);
        v146._0_16_ = *((v40 + 0x1a20) as *mut [u8; 16]);
        v147._0_16_ = *((v40 + 0x1a30) as *mut [u8; 16]);
        v148 = *((v40 + 0x1a40) as *mut u64);
        __RNvMs9_NtCsknDSj2gI8Pz_4gpui3appNtB5_3App13prepare_spawn(v21,v49,0x1095166b8);
        v170 = v153;
        v171 = v154;
        v172 = v155;
        v173 = v156;
        v174 = v157;
        v175 = v158;
        v176 = v159;
        v5._4_12_ = v151._0_12_;
        v5._0_4_ = v150;
        v168._0_16_ = v21._0_16_;
        v169._0_16_ = v152._0_16_;
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
        v53 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x7b30,0x10) as *mut [u8; 16];
        v46 = &mut v6; // branch-flip
        a5 = v13;
        if v53 != core::ptr::null_mut__ {
          a2 = &mut v53[0x700];
          memcpy(v53,&mut v19,0x79d0);
          v53[0x79d][0] = v2;
          *(&mut v53[0x7a1][1] as *mut u64) = v100;
          *(&mut v53[0x7a1][9] as *mut u64) = v101;
          *(&mut v53[0x7a2][1] as *mut u64) = v102;
          *(&mut v53[0x7a2][9] as *mut u64) = v103;
          *(&mut v53[0x7a3][1] as *mut u64) = v104;
          *(&mut v53[0x7a3][9] as *mut u64) = CONCAT17(v106,v105);
          v51 = *((v48 as i64 + 0x77) as *mut u64);
          *(v53[0x7a4] as *mut u64) = *((v48 as i64 + 0x6f) as *mut u64);
          *(&mut v53[0x7a4][8] as *mut u64) = v51;
          *(&mut v53[0x79d][1] as *mut u64) = v33;
          *(&mut v53[0x79d][9] as *mut u64) = v93;
          *(&mut v53[0x79e][1] as *mut u64) = v94;
          *(&mut v53[0x79e][9] as *mut u64) = v95;
          *(&mut v53[0x79f][1] as *mut u64) = v96;
          *(&mut v53[0x79f][9] as *mut u64) = v97;
          *(&mut v53[0x7a0][1] as *mut u64) = v98;
          *(&mut v53[0x7a0][9] as *mut u64) = v99;
          *(v53[0x7a6] as *mut u64) = v113;
          *(&mut v53[0x7a6][8] as *mut u64) = v114;
          *(v53[0x7a5] as *mut u64) = v111;
          *(&mut v53[0x7a5][8] as *mut u64) = v112;
          *(v53[0x7a7] as *mut u64) = v34;
          *(&mut v53[0x7a7][8] as *mut u64) = v85;
          *(v53[0x7a8] as *mut u64) = v86;
          *(&mut v53[0x7a8][8] as *mut u64) = v87;
          *(v53[0x7a9] as *mut *mut [u8; 16]) = v57;
          *(&mut v53[0x7a9][8] as *mut u64) = v115;
          *(v53[0x7aa] as *mut u64) = v116;
          v51 = *((*a4 as i64 + 8) as *mut u64);
          *(&mut v53[0x7aa][8] as *mut u64) = *(*a4 as *mut u64);
          *(v53[0x7ab] as *mut u64) = v51;
          *(&mut v53[0x7ab][8] as *mut u32) = *(a4[1] as *mut u32);
          *(&mut v53[0x7ac][0xc] as *mut u32) = v110;
          *(&mut v53[0x7ab][0xc] as *mut u64) = v109._0_8_;
          *(&mut v53[0x7ac][4] as *mut u64) = v109._8_8_;
          v53[0x7ad][0] = a7;
          v53[0x7ad][1] = a6;
          v53[0x7ad][2] = v39;
          v53[0x7ad][3] = v2 != 0xff;
          v53[0x7ad][4] = v55 as u8;
          *(&mut v53[0x7ad][8] as *mut i64) = v56;
          *(v53[0x7ae] as *mut *mut [u8; 16]) = v52;
          v56 = v13[4];
          *(&mut v53[0x7ae][8] as *mut i64) = v13[3];
          *(v53[0x7af] as *mut i64) = v56;
          *(&mut v53[0x7b1][8] as *mut u64) = v148;
          *(&mut v53[0x7af][8] as *mut [u8; 16]) = v146._0_16_;
          *(&mut v53[0x7b0][8] as *mut [u8; 16]) = v147._0_16_;
          v53[0x7b2][0] = 0;
          __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
          v43 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x10,8) as *mut u64;
          a3 = v52;
          if v43 != core::ptr::null_mut__ {
            /* kuna: unstructured goto to label_10044975c */ panic!("kuna: unstructured goto to label_10044975c");
          }
        }
        else {
// label_1004498ac:
          v53 = v46;
          __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(0x10,0x7b30);
          a3 = v52;
        }
        __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x10);
        v56 = v45;
// label_1004498c4:
        __RINvMs6_NtCs3fRkGY2FHAU_9hashbrown3rawINtB6_8RawTableTNtNtCs3D23YHuNlAj_7deltadb8worktree13WorktreeLabelNtNtCshxvaOLs88l5_5alloc6string6StringEE14reserve_rehashNCINvNtB8_3map11make_hasherBQ_B1E_INtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE0ECs8hsSsqM5tuH_9delta_app(v6,v56,v38);
      }
    }
  }
  __RNvNtNtCsknDSj2gI8Pz_4gpui3app10entity_map18double_lease_panic(_readcore::cell::Cell_bool_ui::components::popover_menu::PopoverMenuHandle_ui::components::context_menu::ContextMenu_diff_store::DiffSelectiondiff_store::DiffSetpane::ReviewChangesStatuspane::FileDisplayOverridespane::Panetext_input::TextInputproject_panel::ProjectPaneldiff_view::DiffViewthread_view::ThreadViewchanges_panel::ChangesPanellocal_turns::LocalTurnseditor6::Editorinline_terminal::emulator::InlineTerminaldiff_store::branch_base::BranchBaseModeldiff_store::thread_diff::ThreadDiffdelta_common::onboarding::LlmProviderOnboardingdelta_common::cloud_runner_session::CloudRunnerSessionpane::image_file::ImageViewerpane::loading_tab::LoadingTabthread_view::background_terminals::BackgroundTerminalsdelta_app::subagent_view::SubagentViewdelta_app::thread_upload::ThreadUploaddelta_app::feedback_modal::FeedbackModaldelta_app::native_thread_view::NativeThreadViewdelta_app::native_thread_view::SubthreadTabViewdelta_runner::thread_turns::ThreadTurnsthread::actor_cache::ActorCachedelta_app::auto_update::VersionStripdelta_app::cloud_session::CloudSessiondelta_app::repository_store::RepositoryStoredelta_app::workspace::Workspacedelta_app::native_thread_view::shell_warmer::ShellWarmerdelta_app::native_thread_view::branch_picker::WorktreeBranchPickerdelta_app::native_thread_view::worktree_menu::WorktreeMenudelta_app::native_thread_view::worktree_menu::CopyWorktreeMenudelta_app::native_thread_view::worktree_mounts::WorktreeMountsdelta_app::native_thread_view::interactive_shells::InteractiveShellsdelta_app::native_thread_view::git_worktree_picker::GitWorktreePickerdelta_app::titlebar::application_menu::ApplicationMenuui::components::context_menu::ContextMenu_,4,_delta_app::native_thread_view::worktree_mounts::WorktreeMountsdelta_app::native_thread_view::interactive_shells::InteractiveShellsdelta_app::native_thread_view::git_worktree_picker::GitWorktreePickerdelta_app::titlebar::application_menu::ApplicationMenuui::components::context_menu::ContextMenu_,0x3e,0x109507858);
// label_100449928:
  __RNvNtNtCsknDSj2gI8Pz_4gpui3app10entity_map18double_lease_panic(_readcore::cell::Cell_bool_ui::components::popover_menu::PopoverMenuHandle_ui::components::context_menu::ContextMenu_diff_store::DiffSelectiondiff_store::DiffSetpane::ReviewChangesStatuspane::FileDisplayOverridespane::Panetext_input::TextInputproject_panel::ProjectPaneldiff_view::DiffViewthread_view::ThreadViewchanges_panel::ChangesPanellocal_turns::LocalTurnseditor6::Editorinline_terminal::emulator::InlineTerminaldiff_store::branch_base::BranchBaseModeldiff_store::thread_diff::ThreadDiffdelta_common::onboarding::LlmProviderOnboardingdelta_common::cloud_runner_session::CloudRunnerSessionpane::image_file::ImageViewerpane::loading_tab::LoadingTabthread_view::background_terminals::BackgroundTerminalsdelta_app::subagent_view::SubagentViewdelta_app::thread_upload::ThreadUploaddelta_app::feedback_modal::FeedbackModaldelta_app::native_thread_view::NativeThreadViewdelta_app::native_thread_view::SubthreadTabViewdelta_runner::thread_turns::ThreadTurnsthread::actor_cache::ActorCachedelta_app::auto_update::VersionStripdelta_app::cloud_session::CloudSessiondelta_app::repository_store::RepositoryStoredelta_app::workspace::Workspacedelta_app::native_thread_view::shell_warmer::ShellWarmerdelta_app::native_thread_view::branch_picker::WorktreeBranchPickerdelta_app::native_thread_view::worktree_menu::WorktreeMenudelta_app::native_thread_view::worktree_menu::CopyWorktreeMenudelta_app::native_thread_view::worktree_mounts::WorktreeMountsdelta_app::native_thread_view::interactive_shells::InteractiveShellsdelta_app::native_thread_view::git_worktree_picker::GitWorktreePickerdelta_app::titlebar::application_menu::ApplicationMenuui::components::context_menu::ContextMenu_,4,_pane::loading_tab::LoadingTabthread_view::background_terminals::BackgroundTerminalsdelta_app::subagent_view::SubagentViewdelta_app::thread_upload::ThreadUploaddelta_app::feedback_modal::FeedbackModaldelta_app::native_thread_view::NativeThreadViewdelta_app::native_thread_view::SubthreadTabViewdelta_runner::thread_turns::ThreadTurnsthread::actor_cache::ActorCachedelta_app::auto_update::VersionStripdelta_app::cloud_session::CloudSessiondelta_app::repository_store::RepositoryStoredelta_app::workspace::Workspacedelta_app::native_thread_view::shell_warmer::ShellWarmerdelta_app::native_thread_view::branch_picker::WorktreeBranchPickerdelta_app::native_thread_view::worktree_menu::WorktreeMenudelta_app::native_thread_view::worktree_menu::CopyWorktreeMenudelta_app::native_thread_view::worktree_mounts::WorktreeMountsdelta_app::native_thread_view::interactive_shells::InteractiveShellsdelta_app::native_thread_view::git_worktree_picker::GitWorktreePickerdelta_app::titlebar::application_menu::ApplicationMenuui::components::context_menu::ContextMenu_,0x1d,0x109507858);
  (*(SoftwareBreakpoint(1,0x100449950) as *mut *const ()))();
  return;
// label_10044975c:
  *v43 = v53 as u64;
  v43[1] = 0x109508b48;
  __RINvMNtCshe69um9x0vu_9scheduler8executorNtB3_13LocalExecutor5spawnINtNtCs8Mbv00yxnRz_4core3pin3PinINtNtCshxvaOLs88l5_5alloc5boxed3BoxDNtNtNtB17_6future6future6Futurep6OutputINtNtB17_6result6ResultNtNtCs6GMvA002GQE_4pane9file_open15FileOpenOutcomeNtCs6SvTSpOxgPN_6anyhow5ErrorEEL_EEECs8hsSsqM5tuH_9delta_app(&mut v19,v49 + 0x298,v43,0x109508b68,0x1095166b8);
  __RNvNtCs6GMvA002GQE_4pane9file_open17observe_file_open(a0,&mut v19,v49);
  __RNvXs7_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9AnyEntityNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(&mut v27);
  v49 = CONCAT44(v80,v79);
  if v49 == -1 {
    return;
  }
  v40 = *((v49 + 8) as *mut i64);
  *((v49 + 8) as *mut i64) = v40 + -1;
  LORelease();
  if v40 != 1 {
    return;
  }
  DataMemoryBarrier(2,1);
  v40 = 0x50;
  v51 = 8;
  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v49,v40,v51);
  return;
}