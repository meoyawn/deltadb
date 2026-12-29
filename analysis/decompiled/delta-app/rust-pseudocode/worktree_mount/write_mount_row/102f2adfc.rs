// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: worktree_mount::write_mount_row
// Address: 0x102f2adfc; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvCs22YO9kUvf1T_14worktree_mount15write_mount_row(mut a0: u64, mut a1: *mut (), mut a2: *mut (), mut a3: *mut struct_136) -> i64 // early-return
{
  let mut v1: [u8; 16]; // d2 | q2 | stack - 0x168 | stack - 0x170 | stack - 0x1f7
  let mut v2: [u8; 16]; // d0 | q0 | q1 | stack - 0x108 | stack - 0x110 | stack - 0x23e | stack - 0xe0
  let mut v3: u64; // stack - 0x298 | x27
  let mut v4: [u8; 16]; // q1 | stack - 0x170 | stack - 0x2b8 | stack - 0xd7 | stack - 0xd8 | stack - 0xdf | stack - 0xe0 | x22
  let mut v5: [u8; 8]; // stack - 0x278 | x20
  let mut v6: i64; // stack - 0x180 | x24
  let mut v7: u64; // stack - 0x170 | stack - 0x2b8 | x22
  let mut v8: *mut i64; // stack - 0xf0 | x26
  let mut v9: *mut u64; // stack - 0x278 | x25 | x27
  let mut v10: [u64; 2]; // stack - 0x198
  let mut v11: [u8; 9]; // stack - 0xa0
  let mut v12: u8; // stack - 0xd0
  let mut v13: *mut i64; // d0 | stack - 0x2e8 | stack - 0xf0 | x1 | x19 | x26 | x8
  let mut v14: u64; // stack - 0x2d0 | x19
  let mut v15: i64; // d0 | d1 | stack - 0x180 | x0 | x24
  let mut v16: *mut (); // stack - 0x260 | stack - 0x270 | x24
  let mut v17: *mut i64; // stack - 0x210 | stack - 0x2e8 | stack - 0xf0 | x12 | x8
  let mut v18: *mut (); // stack - 0x218 | stack - 0x228 | x26
  let mut v19: u64; // stack - 0x248 | stack - 0x258 | x20 | x28
  let mut v20: [u8; 17]; // stack - 0x71
  let mut v21: *mut (); // stack - 0x2f8 | x0 | x1 | x22 | x23 | x8
  let mut v22: i64; // stack - 0x260 | stack - 0xe0 | x0 | x23 | x8
  let mut v23: *mut i64; // x0
  let mut v24: *mut i64; // stack - 0x280 | stack - 0xe0 | stack - 0xf0 | x1 | x19
  let mut v25: u8; // w9
  let mut v26: u64; // x9
  let mut v27: u64; // stack - 0x258 | x20 | x9
  let mut v28: u64; // x9
  let mut v29: u64; // x9
  let mut v30: u64; // x9
  let mut v31: u64; // x9
  let mut v32: u64; // x9
  let mut v33: u64; // x9
  let mut v34: u8; // w10
  let mut v35: u64; // x10
  let mut v36: u64; // x10
  let mut v37: u64; // x10
  let mut v38: u64; // x10
  let mut v39: u64; // x10
  let mut v40: u64; // x10
  let mut v41: u64; // x10
  let mut v42: u64; // x10
  let mut v43: *mut (); // x13
  let mut v44: *mut (); // x13
  let mut v45: *mut (); // x13
  let mut v46: *mut (); // x13
  let mut v47: *mut (); // x13
  let mut v48: *mut (); // x13
  let mut v49: *mut (); // x13
  let mut v50: *mut (); // x13
  let mut v51: *mut (); // x13
  let mut v52: u64; // stack - 0x2d0 | x19
  let mut v53: *mut (); // stack - 0x310 | x0 | x19 | x8
  let mut v54: u8; // stack - 0x208 | stack - 0x308 | stack - 0xe8 | w20
  let mut v55: u64; // stack - 0x178 | x1 | x10 | x20 | x25
  let mut v56: i64; // stack - 0x2a0 | x0 | x20 | x28 | x8
  let mut v57: *mut (); // stack - 0x280 | x0 | x23
  let mut v58: *mut (); // stack - 0x260 | stack - 0x270 | x24
  let mut v59: *mut u64; // stack - 0x278 | stack - 0x2d8 | x25 | x27
  let mut v60: *mut u64; // stack - 0x278 | x25 | x27
  let mut v61: u64; // stack - 0x308 | x0 | x28
  let mut v62: [u8; 16]; // b0 | d0 | h0 | q0 | s0 | stack - 0xe7 | stack - 0xe8 | stack - 0xf0 | x1:x0
  let mut v63: u8; // q0
  let mut v64: u8; // q0
  let mut v65: [u8; 6]; // q0
  let mut v66: u8; // q0
  let mut v67: [u8; 5]; // q0
  let mut v68: u8; // q0
  let mut v69: u32; // q0
  let mut v70: u8; // q0
  let mut v71: [u8; 3]; // q0
  let mut v72: u8; // q0
  let mut v73: u16; // q0
  let mut v74: u8; // q0
  let mut v75: *mut (); // stack - 0x300 | x0 | x12
  let mut v76: *mut (); // stack - 0x2f0 | x0 | x12
  let mut v77: *mut i64; // stack - 0x2e8 | stack - 0xf0 | x12 | x8
  let mut v78: *mut (); // stack - 0x218 | stack - 0x228 | stack - 0x2e0 | x2 | x26
  let mut v79: *mut u64; // stack - 0x278 | stack - 0x2d8 | x12 | x25 | x27
  let mut v80: *mut i64; // d0 | stack - 0x2c8 | stack - 0x2e8 | stack - 0xf0 | x8
  let mut v81: u64; // q0 | stack - 0x178 | stack - 0x2c0 | x25
  let mut v82: *mut i64; // stack - 0x2a8 | stack - 0xf0 | x26
  let mut v83: i64; // d0 | stack - 0x2a0 | x0 | x20 | x28
  let mut v84: u64; // q0 | stack - 0x298 | x0 | x27
  let mut v85: u64; // d0 | ram 0x106fe7200 | stack - 0x188 | stack - 0x290 | x1 | x14
  let mut v86: *mut u64; // stack - 0x278 | stack - 0x288 | stack - 0x2d8 | x12 | x25 | x27
  let mut v87: *mut i64; // stack - 0x280 | x0 | x19 | x23
  let mut v88: [u8; 8]; // q0 | ram 0x107bba6e0 | stack - 0x278 | x20
  let mut v89: *mut i64; // stack - 0x268 | stack - 0x2f0 | stack - 0xf0 | x0 | x12 | x19
  let mut v90: *mut (); // stack - 0x260 | stack - 0x270 | x24
  let mut v91: *mut (); // stack - 0x250 | x0 | x13 | x22
  let mut v92: u64; // stack - 0x248 | stack - 0x258 | x28
  let mut v93: u8; // stack - 0x240 | w8
  let mut v94: u8; // stack - 0x23f | w9
  let mut v95: [u8; 13]; // stack - 0x23e
  let mut v96: [u8; 3]; // stack - 0x231
  let mut v97: [u8; 5]; // stack - 0x22e
  let mut v98: u8; // stack - 0x229 | w10
  let mut v99: *mut (); // stack - 0x220 | stack - 0x300 | x0 | x12
  let mut v100: *mut (); // stack - 0x218 | stack - 0x228 | x26
  let mut v101: u8; // stack - 0x208 | stack - 0x308 | stack - 0xe8 | w20 | w8
  let mut v102: i64; // d0 | d1 | stack - 0x180 | stack - 0x207
  let mut v103: u64; // q0 | q1 | stack - 0x178 | stack - 0x1ff
  let mut v104: u64; // d1 | stack - 0x160 | stack - 0x1e7 | stack - 0xc7
  let mut v105: u64; // q1 | stack - 0x158 | stack - 0x1df | stack - 0xbf
  let mut v106: u64; // d0 | stack - 0x150 | stack - 0x1d7
  let mut v107: u64; // q0 | stack - 0x148 | stack - 0x1cf
  let mut v108: u64; // d0 | d1 | stack - 0x140 | stack - 0x1c7
  let mut v109: u64; // q0 | q1 | stack - 0x138 | stack - 0x1bf
  let mut v110: u64; // d1 | d2 | stack - 0x130 | stack - 0x1b7 | stack - 0x97
  let mut v111: [u8; 7]; // stack - 0x1af
  let mut v112: u8; // stack - 0x1a8
  let mut v113: [u8; 7]; // stack - 0x1a7
  let mut v114: u64; // q0 | stack - 0x1a0
  let mut v115: u64; // stack - 0x188 | x14
  let mut v116: u64; // q0 | q1 | stack - 0x178 | x25
  let mut v117: u64; // d2 | stack - 0x170 | stack - 0x2b8 | x22
  let mut v118: u64; // q2 | stack - 0x168
  let mut v119: u64; // d1 | stack - 0x160 | stack - 0xc7
  let mut v120: u64; // q1 | stack - 0x158 | stack - 0xbf
  let mut v121: u64; // d0 | stack - 0x150
  let mut v122: u64; // q0 | stack - 0x148
  let mut v123: u64; // d0 | d1 | stack - 0x140
  let mut v124: u64; // q0 | q1 | stack - 0x138
  let mut v125: u64; // d1 | d2 | stack - 0x130 | stack - 0x97
  let mut v126: u64; // q1 | q2 | stack - 0x128 | stack - 0x1af
  let mut v127: u64; // d0 | stack - 0x110
  let mut v128: u64; // q0 | stack - 0x108
  let mut v129: u8; // q0 | stack - 0xe8 | w20
  let mut v130: [u8; 7]; // q0 | stack - 0xe7
  let mut v131: u8; // stack - 0xe0
  let mut v132: [u8; 7]; // stack - 0xdf
  let mut v133: u8; // stack - 0xd8
  let mut v134: [u8; 7]; // stack - 0xd7
  let mut v135: [u8; 7]; // stack - 0xcf
  let mut v136: u8; // stack - 0xc8
  let mut v137: u64; // d1 | stack - 0xc7
  let mut v138: u64; // q1 | stack - 0xbf
  let mut v139: i64; // d0 | stack - 0xb0
  let mut v140: i64; // q0 | stack - 0xa8
  let mut v141: u64; // d2 | stack - 0x97
  let mut v142: [u8; 7]; // stack - 0x8f
  let mut v143: u8; // stack - 0x88
  let mut v144: [u8; 7]; // stack - 0x87
  let mut v145: u64; // q1 | stack - 0x80
  
  __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(v10,&mut (*a3).field_0x8[0x28]);
  v59 = core::ptr::null_mut__;
  v60 = (*a3).field_0x58;
  v27 = v60 as i64 * 5;
  v52 = v60 as i64 * 0x14;
  if SUB168(ZEXT816(v60) * ZEXT816(0x14),8) != 0 {
    /* kuna: unstructured goto to label_102f2af08 */ panic!("kuna: unstructured goto to label_102f2af08");
  }
  if (v27 & 0x3fffffffffffffff) >> 0x3d != 0 {
    /* kuna: unstructured goto to label_102f2af08 */ panic!("kuna: unstructured goto to label_102f2af08");
  }
  v58 = (*a3).field_0x50;
  if v52 != 0 {
    /* kuna: unstructured goto to label_102f2aee0 */ panic!("kuna: unstructured goto to label_102f2aee0");
  }
  v9 = core::ptr::null_mut__;
  v21 = 0x1 as *mut ();
  v55 = v35;
  v91 = v43;
  loop {
    v57 = v21;
    v59 = v9;
    if v60 != core::ptr::null_mut__ {
      memcpy(v57,v58,v52);
      v27 = v26;
      v55 = v36;
      v91 = v44;
    }
    if (*a3).field_0x60 != -1 {
      /* kuna: unstructured goto to label_102f2af14 */ panic!("kuna: unstructured goto to label_102f2af14");
    }
    v58 = 0xffffffffffffffff as *mut ();
    v79 = v59;
// label_102f2ae94:
    v59 = v10;
    if (*a3).field_0xc8 != 0x2 {
      /* kuna: unstructured goto to label_102f2af2c */ panic!("kuna: unstructured goto to label_102f2af2c");
    }
    v21 = a1;
    v78 = a2;
    v54 = 0x2;
    if (*a3).field_0x0 == 1 {
      /* kuna: unstructured goto to label_102f2afac */ panic!("kuna: unstructured goto to label_102f2afac");
    }
// label_102f2aeb8:
    v98 = v55 as u8;
    v94 = v27 as u8;
    v52 = 0;
    a2 = (*a3).field_0xa8;
    v61 = a0;
    if (0xfffffffffffffffe as *mut ()) <= a2 {
      /* kuna: unstructured goto to label_102f2afc8 */ panic!("kuna: unstructured goto to label_102f2afc8");
    }
    loop {
      v98 = v55 as u8;
      v94 = v27 as u8;
      a2 = (*a3).field_0xb8;
      if 0 <= (a2 as i64) { // branch-flip
        v61 = a0;
        if a2 == core::ptr::null_mut__ {
          v75 = 0x1 as *mut ();
          /* kuna: unstructured goto to label_102f2afc8 */ panic!("kuna: unstructured goto to label_102f2afc8");
        }
        a1 = (*a3).field_0xb0;
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
        v55 = 1;
        v53 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(a2,1) as *mut ();
        if v53 != core::ptr::null_mut__ {
          v75 = v53;
          memcpy(v53,a1,a2 as u64);
          v91 = v51;
          v94 = v25;
          v98 = v34;
          /* kuna: unstructured goto to label_102f2afc8 */ panic!("kuna: unstructured goto to label_102f2afc8");
        }
      }
      else {
        v55 = 0;
        a1 = v21;
      }
      __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(v55,a2);
// label_102f2aee0:
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v59 = 0x1 as *mut u64;
      v21 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v52,1) as *mut ();
      v9 = v60;
      v55 = v37;
      v91 = v45;
      v27 = v28;
      if v21 != core::ptr::null_mut__ {
        break;
      }
// label_102f2af08:
      __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(v59,v52);
      v27 = v29;
      v55 = v38;
      v91 = v46;
// label_102f2af14:
      v58 = (*a3).field_0x70;
      if 0 <= (v58 as i64) {
        /* kuna: unstructured goto to label_102f2affc */ panic!("kuna: unstructured goto to label_102f2affc");
      }
      v55 = 0;
      loop {
        __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(v55,v58);
// label_102f2af2c:
        v139 = (*a3).field_0x100;
        v140 = (*a3).field_0x108;
        v62[0] = (*a3).field_0xc0[0];
        v62[1] = (*a3).field_0xc0[1];
        v62[2] = (*a3).field_0xc0[2];
        v62[3] = (*a3).field_0xc0[3];
        v62[4] = (*a3).field_0xc0[4];
        v62[5] = (*a3).field_0xc0[5];
        v62[6] = (*a3).field_0xc0[6];
        v62[7] = (*a3).field_0xc0[7];
        v62[8] = (*a3).field_0xc8;
        v63 = (*a3).field_0xc9[0];
        v64 = (*a3).field_0xc9[1];
        v66 = (*a3).field_0xc9[2];
        v68 = (*a3).field_0xc9[3];
        v70 = (*a3).field_0xc9[4];
        v72 = (*a3).field_0xc9[5];
        v74 = (*a3).field_0xc9[6];
        v73 = CONCAT11(v74,v72);
        v71 = CONCAT21(v73,v70);
        v69 = CONCAT31(v71,v68);
        v67 = CONCAT41(v69,v66);
        v65 = CONCAT51(v67,v64);
        v62._9_7_ = CONCAT61(v65,v63);
        v2._0_16_ = *(&mut (*a3).field_0xc9[7] as *mut [u8; 16]);
        v13 = SUB168(v62._0_16_,0);
        v134 = SUB167(v2._0_16_,9);
        v133 = SUB161(v2._0_16_,8);
        v132 = SUB167(v2._0_16_,1);
        v131 = SUB161(v2._0_16_,0);
        v129 = v62[8];
        v130 = v62._9_7_;
        __RNvXs0_NtCs3D23YHuNlAj_7deltadb7historyNtB5_14HistoryVersionNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(v11,&mut a3[1]);
        (*(*(*a3).field_0xe0 as *mut *const ()))(&mut v12,(*a3).field_0xf8,(*a3).field_0xe8,(*a3).field_0xf0);
        v77 = v13;
        v126 = CONCAT17(v143,v142);
        v123 = *((v59 as i64 + 0xf1) as *mut u64);
        v124 = *((v59 as i64 + 0xf9) as *mut u64);
        v125 = v141;
        *((v59 as i64 + 0x77) as *mut u64) = CONCAT71(v144,v143);
        *((v59 as i64 + 0x7f) as *mut u64) = v145;
        v118 = CONCAT17(v136,v135);
        v15 = CONCAT17(v131,v130);
        v116 = CONCAT17(v133,v132);
        v117 = CONCAT17(v12,v134);
        v119 = v137;
        v120 = v138;
        v121 = *((v59 as i64 + 0xe1) as *mut u64);
        v122 = *((v59 as i64 + 0xe9) as *mut u64);
        v27 = v30;
        v55 = v39;
        v91 = v47;
        v21 = a1;
        v78 = a2;
        v54 = v129;
        if (*a3).field_0x0 != 1 {
          /* kuna: unstructured goto to label_102f2aeb8 */ panic!("kuna: unstructured goto to label_102f2aeb8");
        }
// label_102f2afac:
        __RNvXs0_NtCs3D23YHuNlAj_7deltadb7historyNtB5_14HistoryVersionNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v13,(*a3).field_0x8);
        v98 = v40 as u8;
        v94 = v31 as u8;
        v52 = 1;
        a2 = (*a3).field_0xa8;
        v27 = v31;
        v55 = v40;
        v91 = v48;
        v61 = a0;
        if a2 <= (0xfffffffffffffffd as *mut ()) {
          break;
        }
// label_102f2afc8:
        if (*a3).field_0x78 == -1 {
          a0 = 0xffffffffffffffff;
          v93 = 0xff;
// label_102f2b0f0:
          v83 = *v59;
          v84 = v59[1];
          v108 = v123;
          v109 = v124;
          v110 = v125;
          v111 = v126 as [u8; 7];
          v114 = *((v59 as i64 + 0x7f) as *mut u64);
          v113 = ((*((v59 as i64 + 0x77) as *mut u64) as u64) >> 8) as [u8; 7];
          v112 = *((v59 as i64 + 0x77) as *mut u64) as u8;
          v106 = v121;
          v107 = v122;
          v1._8_8_ = v118;
          v1._0_8_ = v117;
          v102 = v15;
          v103 = v116;
          v104 = v119;
          v105 = v120;
          v81 = CONCAT71(v130,v129);
          v4._1_7_ = v132;
          v4[0] = v131;
          v4[8] = v133;
          v4._9_7_ = v134;
          v80 = v13;
          v85 = v115;
          v86 = v79;
          v16 = v58;
          v88._0_8_ = v60 as [u8; 8];
          v89 = v76;
          v99 = v75;
          v17 = v77;
          v2._8_8_ = v128;
          v2._0_8_ = v127;
          v95._0_13_ = SUB1613(v2._0_16_,0);
          v97 = ((*((v59 as i64 + 0x95) as *mut u64) as u64) >> 0x18) as [u8; 5];
          v96 = *((v59 as i64 + 0x95) as *mut u64) as [u8; 3];
          v13 = core::ptr::null_mut__;
          v130 = 0;
          v129 = 1;
          v132 = 0;
          v131 = 0;
          v14 = v52;
          v87 = v57;
          v90 = v58;
          v19 = a0;
          v92 = a0;
          v18 = a2;
          v100 = a2;
          v101 = v54;
          __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs22YO9kUvf1T_14worktree_mount(&mut v13,0,1,1,1);
          *((CONCAT71(v130,v129) + CONCAT71(v132,v131)) as *mut u8) = 0x9a;
          v22 = CONCAT71(v132,v131) + 1;
          v132 = ((v22 as u64) >> 8) as [u8; 7];
          v131 = v22 as u8;
          v22 = __RINvXsy_CscrEF41KkH36_9versionedeNtB6_16VersionedUnsized16encode_versionedINtNtCshxvaOLs88l5_5alloc3vec3VechEECs22YO9kUvf1T_14worktree_mount(v84,v85,&mut v13);
          if v22 != 0 {
            /* kuna: unstructured goto to label_102f2b1dc */ panic!("kuna: unstructured goto to label_102f2b1dc");
          }
          v5 = v88._0_8_;
          __RINvNtCs4XOKGQdHBC6_3rmp6encode15write_array_lenINtNtCshxvaOLs88l5_5alloc3vec3VechEECs22YO9kUvf1T_14worktree_mount(&mut v15,&mut v13,v88._0_8_);
          if v15 != 2 {
            v22 = __RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtNtCs4XOKGQdHBC6_3rmp6encode15ValueWriteErrorE4fromCs22YO9kUvf1T_14worktree_mount(v15,v116);
            /* kuna: unstructured goto to label_102f2b1dc */ panic!("kuna: unstructured goto to label_102f2b1dc");
          }
          if v5 == 0 {
            /* kuna: unstructured goto to label_102f2b270 */ panic!("kuna: unstructured goto to label_102f2b270");
          }
          v56 = v5 as i64 * 0x14;
          v24 = v87;
          /* kuna: unstructured goto to label_102f2b254 */ panic!("kuna: unstructured goto to label_102f2b254");
        }
        a0 = (*a3).field_0x88;
        if 0 <= (a0 as i64) {
          if a0 != 0 { // branch-flip
            v53 = (*a3).field_0x80;
            __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
            a1 = 0x1 as *mut ();
            v91 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(a0,1) as *mut ();
            if v91 == core::ptr::null_mut__ {
              /* kuna: unstructured goto to label_102f2aff0 */ panic!("kuna: unstructured goto to label_102f2aff0");
            }
            memcpy(v91,v53,a0);
          }
          else {
            v91 = 0x1 as *mut ();
          }
          v93 = (*a3).field_0x90;
          v94 = (*a3).field_0x91;
          v127 = *((*a3).field_0x92 as *mut u64);
          v128 = *(&mut (*a3).field_0x92[8] as *mut u64);
          *((v59 as i64 + 0x95) as *mut u64) = *(&mut (*a3).field_0x92[0xd] as *mut u64);
          v98 = (*a3).field_0xa7;
          /* kuna: unstructured goto to label_102f2b0f0 */ panic!("kuna: unstructured goto to label_102f2b0f0");
        }
        a1 = core::ptr::null_mut__;
// label_102f2aff0:
        __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(a1,a0);
        v27 = v32;
        v55 = v41;
        v91 = v49;
// label_102f2affc:
        v79 = v59;
        if v58 == core::ptr::null_mut__ {
          v76 = 0x1 as *mut ();
          /* kuna: unstructured goto to label_102f2ae94 */ panic!("kuna: unstructured goto to label_102f2ae94");
        }
        v53 = (*a3).field_0x68;
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
        v55 = 1;
        v21 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v58,1) as *mut ();
        if v21 != core::ptr::null_mut__ {
          v76 = v21;
          memcpy(v21,v53,v58 as u64);
          v27 = v33;
          v55 = v42;
          v91 = v50;
          /* kuna: unstructured goto to label_102f2ae94 */ panic!("kuna: unstructured goto to label_102f2ae94");
        }
      }
    }
  }
  loop {
    v24 = (v24 as i64 + 0x14) as *mut ();
    v56 -= 0x14;
    if v56 == 0 {
      break;
    }
// label_102f2b254:
    v22 = __RINvXsn_CscrEF41KkH36_9versionedAhj14_NtB6_9Versioned16encode_versionedINtNtCshxvaOLs88l5_5alloc3vec3VechEECs22YO9kUvf1T_14worktree_mount(v24,&mut v13);
    if v22 != 0 {
      /* kuna: unstructured goto to label_102f2b1dc */ panic!("kuna: unstructured goto to label_102f2b1dc");
    }
  }
// label_102f2b270:
  v24 = CONCAT71(v132,v131) as *mut i64;
  if v13 == v24 {
    __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs22YO9kUvf1T_14worktree_mount(&mut v13,v24,1,1,1);
    v24 = CONCAT71(v132,v131) as *mut i64;
  }
  *((CONCAT71(v130,v129) + v24 as i64) as *mut u8) = 0xc0;
  v132 = (((v24 as i64 + 1) as u64) >> 8) as [u8; 7];
  v131 = (v24 as i64 + 1) as u8;
  v22 = __RINvXso_CscrEF41KkH36_9versionedINtNtCs8Mbv00yxnRz_4core6option6OptionNtNtCsbDOmPPY3Dh7_4path8abs_path10AbsPathBufENtB6_9Versioned16encode_versionedINtNtCshxvaOLs88l5_5alloc3vec3VechEECs22YO9kUvf1T_14worktree_mount(&mut v16,&mut v13);
  if v22 == 0 {
    v24 = CONCAT71(v132,v131) as *mut i64;
    if v13 == v24 {
      __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs22YO9kUvf1T_14worktree_mount(&mut v13,v24,1,1,1);
      v24 = CONCAT71(v132,v131) as *mut i64;
    }
    *((CONCAT71(v130,v129) + v24 as i64) as *mut u8) = 0xc0;
    v24 = (v24 as i64 + 1) as *mut i64;
    v132 = ((v24 as u64) >> 8) as [u8; 7];
    v131 = SUB81(v24,0);
    if v13 == v24 {
      __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs22YO9kUvf1T_14worktree_mount(&mut v13,v24,1,1,1);
      v24 = CONCAT71(v132,v131) as *mut i64;
    }
    *((CONCAT71(v130,v129) + v24 as i64) as *mut u8) = 0xc0;
    v24 = (v24 as i64 + 1) as *mut i64;
    v132 = ((v24 as u64) >> 8) as [u8; 7];
    v131 = SUB81(v24,0);
    if v101 != 0x2 { // branch-flip
      if v13 == v24 {
        __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs22YO9kUvf1T_14worktree_mount(&mut v13,v24,1,1,1);
        v24 = CONCAT71(v132,v131) as *mut i64;
      }
      *((CONCAT71(v130,v129) + v24 as i64) as *mut u8) = 0x91;
      v132 = (((v24 as i64 + 1) as u64) >> 8) as [u8; 7];
      v131 = (v24 as i64 + 1) as u8;
      v22 = __RINvXs_NtCs3D23YHuNlAj_7deltadb4stubINtB5_4StubNtNtB7_8worktree8WorktreeENtCscrEF41KkH36_9versioned9Versioned16encode_versionedINtNtCshxvaOLs88l5_5alloc3vec3VechEECs22YO9kUvf1T_14worktree_mount(&mut v17,&mut v13);
      if v22 != 0 {
        /* kuna: unstructured goto to label_102f2b1dc */ panic!("kuna: unstructured goto to label_102f2b1dc");
      }
    }
    else {
      if v13 == v24 {
        __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs22YO9kUvf1T_14worktree_mount(&mut v13,v24,1,1,1);
        v24 = CONCAT71(v132,v131) as *mut i64;
      }
      *((CONCAT71(v130,v129) + v24 as i64) as *mut u8) = 0x90;
      v132 = (((v24 as i64 + 1) as u64) >> 8) as [u8; 7];
      v131 = (v24 as i64 + 1) as u8;
    }
    v22 = __RINvXso_CscrEF41KkH36_9versionedINtNtCs8Mbv00yxnRz_4core6option6OptionNtNtCs3D23YHuNlAj_7deltadb7history14HistoryVersionENtB6_9Versioned16encode_versionedINtNtCshxvaOLs88l5_5alloc3vec3VechEECs22YO9kUvf1T_14worktree_mount(&mut v14,&mut v13);
    if ((v22 == 0 && (v22 = __RINvXso_CscrEF41KkH36_9versionedINtNtCs8Mbv00yxnRz_4core6option6OptionNtCs22YO9kUvf1T_14worktree_mount16ManagedMountRootENtB6_9Versioned16encode_versionedINtNtCshxvaOLs88l5_5alloc3vec3VechEEB18_(&mut v18,&mut v13), v22 == 0)) && (v22 = __RINvXso_CscrEF41KkH36_9versionedINtNtCs8Mbv00yxnRz_4core6option6OptionNtNtCs22YO9kUvf1T_14worktree_mount15directory_mount20DirectoryMountRecordENtB6_9Versioned16encode_versionedINtNtCshxvaOLs88l5_5alloc3vec3VechEEB1a_(&mut v19,&mut v13), v22 == 0)) {
      v24 = v13;
      v22 = CONCAT71(v130,v129);
      if v13 != 0xffffffffffffffff as *mut i64 {
        v27 = CONCAT71(v132,v131);
        __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCs22YO9kUvf1T_14worktree_mount25StoredWorktreeMountRecordEBD_(&mut v14);
        v15 = 0;
        v116 = 1;
        v117 = 0;
        v132 = 0x600000;
        v131 = 0x20;
        v13 = &mut v15;
        v130 = 0x10967fd;
        v129 = 0x68;
        v56 = *((v78 as i64 + 0x20) as *mut i64);
        v55 = *((v78 as i64 + 0x28) as *mut u64);
        if __RNvXsi_NtCs8Mbv00yxnRz_4core3fmteNtB5_7Display3fmt(v56 + 0x10,v55,&mut v13) != 0 { // branch-flip
          __RNvNtCs8Mbv00yxnRz_4core6result13unwrap_failed(_a_Display_implementation_returned_an_error_unexpectedlyErrorMountNamespacedirectory_nameAbsPathBufMountRecordKey_,0x37,v20,0x10967f9d0,0x10967fd98);
        }
        else {
          v7 = v117;
          v55 = v116;
          v6 = v15;
          __RNvYNtNtCs3D23YHuNlAj_7deltadb7history10WorktreeIdNtCscrEF41KkH36_9versioned9Versioned19serialize_versionedCs22YO9kUvf1T_14worktree_mount(&mut v13,v78);
          v8 = v13;
          v56 = CONCAT71(v130,v129);
          if v13 == 0xffffffffffffffff as *mut i64 {
            if v6 != 0 {
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v55,v6,1);
            }
            if v24 != core::ptr::null_mut__ {
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v22,v24,1);
              return v56;
            }
            return v56;
          }
          v3 = CONCAT71(v132,v131);
          v62._0_16_ = *(&mut a3[1].field_0x8[0x20] as *mut [u8; 16]);
          v130 = SUB167(v62._0_16_,9);
          v129 = SUB161(v62._0_16_,8);
          v13 = SUB168(v62._0_16_,0);
          __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
          v23 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x10,1) as *mut i64;
          if v23 != core::ptr::null_mut__ {
            *v23 = v13 as i64;
            v23[1] = CONCAT71(v130,v129);
            v89 = v24;
            v14 = 3;
            v80 = v6 as *mut i64;
            v81 = v55;
            v4._8_8_ = 4;
            v4._0_8_ = v7;
            v82 = v8;
            v85 = dat_106fe7200;
            v86 = dat_106fe7208 as *mut u64;
            v87 = v23;
            v88._0_16_ = dat_107bba6e0;
            v83 = v56;
            v84 = v3;
            v90 = v22 as *mut ();
            v19 = v27;
            v62._0_16_ = (**((v21 as i64 + 0x40) as *mut *mut *const ()))(v61,0x107e6a4d4,0x7f,&mut v14,4);
            if SUB168(v62._0_16_,0) == 1 {
              __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueSNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection8SqlValueECs22YO9kUvf1T_14worktree_mount(&mut v14,4);
              return SUB168(v62._0_16_,8);
            }
            __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueSNtNtNtCs3D23YHuNlAj_7deltadb7storage17sqlite_connection8SqlValueECs22YO9kUvf1T_14worktree_mount(&mut v14,4);
            return 0;
          }
        }
        __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0x10); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
      }
      __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCs22YO9kUvf1T_14worktree_mount25StoredWorktreeMountRecordEBD_(&mut v14); // return-dupe
      return v22;
    }
  }
// label_102f2b1dc:
  if v13 != core::ptr::null_mut__ {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(CONCAT71(v130,v129),v13,1);
  }
  __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtCs22YO9kUvf1T_14worktree_mount25StoredWorktreeMountRecordEBD_(&mut v14);
  return v22;
}
