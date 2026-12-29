// Kuna 1.906 unsafe Rust pseudocode, not original or necessarily buildable source.
// Binary SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// Address: 0x10192e8f4
// Symbol: __RNvMsF_NtNtCs3D23YHuNlAj_7deltadb6client3mapINtB5_10OrderedMapNtNtB9_13buffer_anchor12BufferAnchorNtNtCsd3o7nXBhynO_6thread15message_segment14MessageSegmentNtNtB1C_16transcript_index17TranscriptSummaryE6insertCsltTK35yF6pL_14delta_headless
// Demangled: <deltadb::client::map::OrderedMap<deltadb::buffer_anchor::BufferAnchor, thread::message_segment::MessageSegment, thread::transcript_index::TranscriptSummary>>::insert

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMsF_NtNtCs3D23YHuNlAj_7deltadb6client3mapINtB5_10OrderedMapNtNtB9_13buffer_anchor12BufferAnchorNtNtCsd3o7nXBhynO_6thread15message_segment14MessageSegmentNtNtB1C_16transcript_index17TranscriptSummaryE6insertCsltTK35yF6pL_14delta_headless(mut a0: *mut u64, mut a1: *mut [u8; 16], mut a2: *mut u8, mut a3: *mut (), mut a4: *mut ())
{
  let mut v1: u8; // w8
  let mut v2: bool; // tmp
  let mut v3: u32; // w10 | w9
  let mut v4: [u8; 16]; // q1 | stack - 0x1c38 | stack - 0x1c40 | stack - 0x80
  let mut v5: [u8; 16]; // d0 | q0 | stack - 0x1ca0 | stack - 0x85e | stack - 0x85f | stack - 0x860
  let mut v6: u8; // stack - 0x860 | w8
  let mut v7: i64; // stack - 0xf88 | stack - 0xf90 | x0 | x1 | x19 | x8 | x9
  let mut v8: *mut u64; // d0 | stack - 0x1d68 | x8
  let mut v9: *mut u64; // d0 | stack - 0x1d48 | x8
  let mut v10: *mut i64; // stack - 0x758 | x8
  let mut v11: [*mut i64; 2]; // stack - 0x780 | x8
  let mut v12: [*mut i64; 2]; // stack - 0x770 | x8
  let mut v13: *mut i64; // stack - 0x760 | x8
  let mut v14: [*mut i64; 29]; // stack - 0x750 | x8
  let mut v15: [*mut i64; 58]; // stack - 0x320 | x8
  let mut v16: i64; // stack - 0x7c8 | x1
  let mut v17: [*mut i64; 12]; // stack - 0x3e0 | x8
  let mut v18: [*mut i64; 12]; // stack - 0x380 | x8
  let mut v19: *mut i64; // q0 | q1 | stack - 0x1d10 | stack - 0x830 | x0 | x1 | x8
  let mut v20: [u8; 16]; // q0 | stack - 0x838 | stack - 0x840 | x0 | x1 | x8
  let mut v21: *mut i64; // d0 | q0 | stack - 0x820 | x0 | x8
  let mut v22: [u64; 3]; // d0 | stack - 0x1d28
  let mut v23: [u8; 16]; // q1 | stack - 0x1d08 | stack - 0x828
  let mut v24: *mut u64; // d0 | stack - 0x1cc0
  let mut v25: u64; // q1 | stack - 0x1d50
  let mut v26: u64; // q1 | stack - 0x1d30
  let mut v27: *mut u64; // d0 | stack - 0x1ce0
  let mut v28: [u8; 16]; // q0 | ram 0x107d98df0 | stack - 0x1c80 | stack - 0x860 | x8
  let mut v29: [u8; 1840]; // stack - 0x1bb0
  let mut v30: u64; // q1 | stack - 0x1c58 | stack - 0x1d50 | stack - 0x98 | x0
  let mut v31: u64; // stack - 0x1480 | x8 | x9
  let mut v32: u64; // d0 | stack - 0x1c30
  let mut v33: *mut u64; // d0 | stack - 0x1c70 | stack - 0x1d68 | stack - 0xb0 | x8
  let mut v34: [u64; 16]; // stack - 0x1010
  let mut v35: *mut *mut u64; // d0 | stack - 0x828 | x1 | x8
  let mut v36: [*mut i64; 2]; // stack - 0x590 | x8
  let mut v37: [*mut i64; 52]; // stack - 0x580 | x8
  let mut v38: *mut *mut u64; // q0 | stack - 0x858 | x0 | x1 | x8 | x9
  let mut v39: *mut i64; // d1 | stack - 0x850 | x0 | x24 | x8
  let mut v40: i32; // w0
  let mut v41: i64; // stack - 0x848 | stack - 0xf88 | stack - 0xf90 | tmp_ldxn | x0 | x1 | x19 | x24 | x25 | x8 | x9
  let mut v42: *mut u8; // x0
  let mut v43: u64; // stack - 0x1188 | stack - 0x1c60 | x0 | x2 | x21 | x22 | x24 | x8 | x9
  let mut v44: *mut *mut u64; // stack - 0x828 | stack - 0x858 | x0 | x8
  let mut v45: u64; // x0 | x9
  let mut v46: *mut (); // x0
  let mut v47: u64; // d0 | stack - 0x860 | x0 | x2
  let mut v48: *mut *mut i64; // x0
  let mut v49: *mut u64; // x1 | x21
  let mut v50: u64; // x1
  let mut v51: u8; // w8
  let mut v52: i64; // x0 | x23 | x8 | x9
  let mut v53: *mut u64; // x11 | x23 | x8
  let mut v54: *mut *const (); // pc | x8
  let mut v55: i64; // x8
  let mut v56: i64; // x11
  let mut v57: *mut u64; // x11 | x23 | x5 | x9
  let mut v58: *mut u64; // x11
  let mut v59: i64; // x10 | x12 | x8
  let mut v60: *mut i64; // stack - 0x1020 | stack - 0x1478 | x12 | x26
  let mut v61: i64; // x12
  let mut v62: *mut i64; // stack - 0x850 | x24 | x25
  let mut v63: *mut i64; // stack - 0x1020 | x0 | x10 | x12 | x26
  let mut v64: [u8; 16]; // x1:x0
  let mut v65: *mut (); // q0 | stack - 0x1d60 | x1
  let mut v66: u64; // d1 | stack - 0x1d58
  let mut v67: u64; // q0 | stack - 0x1d40 | x1
  let mut v68: u64; // d1 | stack - 0x1d38
  let mut v69: *mut i64; // q1 | stack - 0x1d10
  let mut v70: [u8; 16]; // q0 | stack - 0x1cf8
  let mut v71: u64; // stack - 0x1ce8 | x8
  let mut v72: *mut u64; // q0 | stack - 0x1cd8
  let mut v73: *mut u64; // d1 | stack - 0x1cd0
  let mut v74: *mut u64; // q1 | stack - 0x1cc8
  let mut v75: *mut u64; // q0 | stack - 0x1cb8
  let mut v76: *mut u64; // d1 | stack - 0x1cb0
  let mut v77: *mut u64; // q1 | stack - 0x1ca8
  let mut v78: [u8; 16]; // d1 | q1 | stack - 0x1c90 | stack - 0x848
  let mut v79: *mut (); // q0 | stack - 0x1c68 | stack - 0x1d60 | stack - 0xa8 | x0 | x1
  let mut v80: u64; // d1 | stack - 0x1c60 | stack - 0x1d58 | stack - 0xa0 | x2 | x8
  let mut v81: *mut u64; // d0 | stack - 0x1c50 | stack - 0x1d48
  let mut v82: u64; // q0 | stack - 0x1c48 | stack - 0x1d40
  let mut v83: u64; // d1 | stack - 0x1c40 | stack - 0x1d38
  let mut v84: u64; // q1 | stack - 0x1c38 | stack - 0x1d30
  let mut v85: u64; // q0 | stack - 0x1c28
  let mut v86: u64; // d1 | stack - 0x1c20
  let mut v87: u64; // q1 | stack - 0x1c18
  let mut v88: u64; // d0 | stack - 0x1c10
  let mut v89: u64; // q0 | stack - 0x1c08
  let mut v90: u64; // d1 | stack - 0x1c00
  let mut v91: u64; // q1 | stack - 0x1bf8
  let mut v92: u64; // d0 | stack - 0x1bf0
  let mut v93: u64; // q0 | stack - 0x1be8
  let mut v94: u64; // d1 | stack - 0x1be0
  let mut v95: u64; // q1 | stack - 0x1bd8
  let mut v96: u64; // d0 | stack - 0x1bd0
  let mut v97: u64; // q0 | stack - 0x1bc8
  let mut v98: u64; // d1 | stack - 0x1bc0
  let mut v99: u64; // q1 | stack - 0x1bb8
  let mut v100: *mut i64; // stack - 0x1478 | x10 | x8
  let mut v101: u8; // stack - 0x1470 | w8
  let mut v102: [u8; 7]; // stack - 0x146f
  let mut v103: u64; // stack - 0x1468
  let mut v104: i64; // stack - 0x13f0 | x8
  let mut v105: u64; // stack - 0x13e8
  let mut v106: u64; // stack - 0x13e0
  let mut v107: u64; // stack - 0x13d8
  let mut v108: u64; // stack - 0x1188 | x21
  let mut v109: i64; // stack - 0x1180 | x8
  let mut v110: *mut (); // stack - 0x1178 | stack - 0x1c68 | x1
  let mut v111: u64; // stack - 0x1170 | stack - 0x1c60 | x2
  let mut v112: u64; // stack - 0x1168 | stack - 0x1c58 | x0
  let mut v113: u8; // stack - 0x1160 | w8
  let mut v114: i64; // stack - 0x10e0 | x8
  let mut v115: u64; // stack - 0x10d8
  let mut v116: u64; // stack - 0x10d0
  let mut v117: u64; // stack - 0x10c8
  let mut v118: u8; // stack - 0x10c0 | w8
  let mut v119: u64; // stack - 0x1060
  let mut v120: i64; // stack - 0x1040 | x8
  let mut v121: u64; // stack - 0x1038
  let mut v122: u64; // stack - 0x1030
  let mut v123: u64; // stack - 0x1028
  let mut v124: *mut i64; // stack - 0x1020 | x0 | x10 | x12 | x26
  let mut v125: u32; // stack - 0x1018 | w22
  let mut v126: [u8; 16]; // q0 | stack - 0xf88 | x19 | x8
  let mut v127: [u8; 16]; // q1 | stack - 0xf78
  let mut v128: u8; // stack - 0x85f | w9
  let mut v129: [u8; 6]; // stack - 0x85e
  let mut v130: i64; // d0 | q1 | stack - 0x1d28 | stack - 0x848 | x1 | x24 | x25
  let mut v131: [u8; 16]; // d0 | d1 | q0 | stack - 0x1cf8 | stack - 0x810 | stack - 0x818 | x0 | x1 | x8 | x9
  let mut v132: i64; // q0 | q1 | stack - 0x1ce8 | stack - 0x808 | x1 | x8
  let mut v133: [u8; 16]; // q1 | stack - 0x800 | x1 | x8
  let mut v134: [u8; 16]; // q0 | stack - 0x7f0 | x0 | x1
  let mut v135: i64; // stack - 0x7e0 | x1
  let mut v136: u64; // stack - 0x7d8
  let mut v137: u64; // stack - 0x7c0
  let mut v138: u64; // stack - 0x7b0 | x1 | x8
  let mut v139: i64; // stack - 0x7a8 | x8
  let mut v140: u64; // stack - 0x7a0
  let mut v141: u64; // stack - 0x798 | x1
  let mut v142: u64; // stack - 0x790 | stack - 0x798 | x1
  let mut v143: *mut *mut u64; // stack - 0x668 | stack - 0x818 | stack - 0x858 | x1 | x8
  let mut v144: *mut i64; // stack - 0x660 | stack - 0x810 | stack - 0x820 | stack - 0x830 | stack - 0x850 | x0 | x8
  let mut v145: i64; // stack - 0x150 | x1
  let mut v146: u64; // stack - 0x148
  let mut v147: u64; // d0 | stack - 0x130 | stack - 0x1c30
  let mut v148: u64; // q0 | stack - 0x128 | stack - 0x1c28
  let mut v149: u64; // d1 | stack - 0x120 | stack - 0x1c20
  let mut v150: u64; // q1 | stack - 0x118 | stack - 0x1c18
  let mut v151: u64; // d0 | stack - 0x110 | stack - 0x1c10
  let mut v152: u64; // q0 | stack - 0x108 | stack - 0x1c08
  let mut v153: u64; // d1 | stack - 0x100 | stack - 0x1c00
  let mut v154: u64; // q1 | stack - 0x1bf8 | stack - 0xf8
  let mut v155: u64; // d0 | stack - 0x1bf0 | stack - 0xf0
  let mut v156: u64; // q0 | stack - 0x1be8 | stack - 0xe8
  let mut v157: u64; // d1 | stack - 0x1be0 | stack - 0xe0
  let mut v158: u64; // q1 | stack - 0x1bd8 | stack - 0xd8
  let mut v159: u64; // d0 | stack - 0x1bd0 | stack - 0xd0
  let mut v160: u64; // q0 | stack - 0x1bc8 | stack - 0xc8
  let mut v161: u64; // d1 | stack - 0x1bc0 | stack - 0xc0
  let mut v162: u64; // q1 | stack - 0x1bb8 | stack - 0xb8
  let mut v163: [u8; 16]; // q0 | stack - 0x1c48 | stack - 0xb0
  let mut v164: [u8; 16]; // d1 | q1 | stack - 0x1c38 | stack - 0x1c40 | stack - 0x1c58 | stack - 0x1c60 | stack - 0x98 | stack - 0xa0 | x2 | x8
  let mut v165: [u8; 16]; // q0 | stack - 0x1c48 | stack - 0x90
  
  v119 = 0;
  v6 = *a2;
  v130 = *(&mut a2[0x18] as *mut i64);
  v20._0_16_ = *(&mut a2[0x20] as *mut [u8; 16]);
  v19 = *(&mut a2[0x30] as *mut *mut i64);
  v35 = *(&mut a2[0x38] as *mut *mut *mut u64);
  v21 = *(&mut a2[0x40] as *mut *mut i64);
  v39 = SUB168(*(&mut a2[8] as *mut [u8; 16]),8);
  v38 = SUB168(*(&mut a2[8] as *mut [u8; 16]),0);
  if v6 == 0x2 {
    v131._8_8_ = *(&mut a2[0x50] as *mut *mut i64);
    v132 = *(&mut a2[0x58] as *mut i64);
    v133._0_16_ = *(&mut a2[0x60] as *mut [u8; 16]);
    v134._0_16_ = *(&mut a2[0x70] as *mut [u8; 16]);
    v128 = a2[1];
  }
  v7 = 0;
  v126._0_16_ = ZEXT816(1);
  v131._0_8_ = *(&mut a2[0x48] as *mut *mut *mut u64);
  v41 = __RINvXsg_NtCs3D23YHuNlAj_7deltadb13buffer_anchorNtB6_16BufferAnchorStubNtCscrEF41KkH36_9versioned9Versioned16encode_versionedINtNtCshxvaOLs88l5_5alloc3vec3VechEECsltTK35yF6pL_14delta_headless(&mut v6,&mut v7);
  if v41 == 0 {
    v41 = v126._0_8_;
    if v7 == -1 {
      /* kuna: unstructured goto to label_10192fd7c */ panic!("kuna: unstructured goto to label_10192fd7c");
    }
    __RNvXsE_NtCs4z3ic4TTpvl_5bytes5bytesNtB5_5BytesINtNtCs8Mbv00yxnRz_4core7convert4FromINtNtCshxvaOLs88l5_5alloc3vec3VechEE4from(&mut v8,&mut v7);
    __RNvXsr_NtCsd3o7nXBhynO_6thread15message_segmentNtB5_14MessageSegmentNtNtCs3D23YHuNlAj_7deltadb9replicate9Replicate7to_stub(&mut v6,a3,a4);
    v7 = 0;
    v126._0_16_ = ZEXT816(1);
    v41 = __RINvXss_NtCsd3o7nXBhynO_6thread15message_segmentNtB6_18MessageSegmentStubNtCscrEF41KkH36_9versioned9Versioned16encode_versionedINtNtCshxvaOLs88l5_5alloc3vec3VechEECsltTK35yF6pL_14delta_headless(&mut v6,&mut v7);
    if v41 != 0 {
      /* kuna: unstructured goto to label_10192fda4 */ panic!("kuna: unstructured goto to label_10192fda4");
    }
    if v7 == -1 {
      v41 = v126._0_8_;
      /* kuna: unstructured goto to label_10192fdbc */ panic!("kuna: unstructured goto to label_10192fdbc");
    }
    __RNvXsE_NtCs4z3ic4TTpvl_5bytes5bytesNtB5_5BytesINtNtCs8Mbv00yxnRz_4core7convert4FromINtNtCshxvaOLs88l5_5alloc3vec3VechEE4from(&mut v9,&mut v7);
    v43 = CONCAT62(v129,CONCAT11(v128,v6));
    v41 = 0xf;
    if 0xf <= v43 {
      v41 = v43 - 0xf;
    }
    match v41 {
      0 => {
        if (v130 != -1 && (v130 != 0)) {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v20._0_8_,v130,1);
        }
        if (v19 != 0xffffffffffffffff as *mut i64 && (v19 != core::ptr::null_mut__)) {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v35,v19,1);
        }
        if (v131._0_8_ != 0xffffffffffffffff as *mut *mut u64 && (v131._0_8_ != core::ptr::null_mut__)) {
          v144 = v131._8_8_;
          v143 = v131._0_8_;
// label_10192f3b8:
          v47 = 1;
// label_10192f3bc:
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v144,v143,v47);
        }
      }
      1 => {
        if v21 != 0xffffffffffffffff as *mut i64 {
          if v21 != 0x2 as *mut i64 { // branch-flip
            if v133._8_8_ != 0 {
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v134._0_8_,v133._8_8_,1);
            }
            if v135 != 0 {
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v136,v135,1);
            }
            v43 = v141 ^ 0x8000000000000000;
            if 0 <= (v141 as i64) {
              v43 = 2;
            }
            if v43 != 0 {
              if v43 != 1 { // branch-flip
                v51 = 200;
                v142 = v141;
              }
              else {
                v51 = 0xd0;
              }
              if v142 != 0 {
                __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*((&mut v38 as i64 + v51 as u64) as *mut u64),v142,1);
              }
            }
            if v16 != 0 {
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v137,v16,1);
            }
            if (v21 != core::ptr::null_mut__ && (v131._0_8_ != core::ptr::null_mut__)) {
              (**(&mut (v131._0_8_ as u64)[4] as *mut *mut *const ()))(v133._0_8_,v131._8_8_,v132);
            }
            if v138 != 0 {
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v139,v138,1);
            }
          }
          else {
            (**(&mut (v131._0_8_ as u64)[4] as *mut *mut *const ()))(v133._0_8_,v131._8_8_,v132);
          }
        }
        if (v38 != core::ptr::null_mut__ && (v39 != core::ptr::null_mut__)) {
          (*(v39[4] as *mut *const ()))(v20._8_8_,v130,v20._0_8_);
        }
        if (v143 != 0xffffffffffffffff as *mut *mut u64 && (v143 != core::ptr::null_mut__)) {
          /* kuna: unstructured goto to label_10192f3b8 */ panic!("kuna: unstructured goto to label_10192f3b8");
        }
      }
      2 | 10 | 0xe => {
        break;
      }
      3 => {
        v41 = *v15[0];
        *v15[0] = v41 + -1;
        LORelease();
        if v41 == 1 {
          DataMemoryBarrier(2,1);
          __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArceE9drop_slowCs3pIKjI4cEDT_11apply_patch(v15);
        }
        if v19 != core::ptr::null_mut__ {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v35,v19,1);
        }
        if (v135 != -1 && (v135 != 0)) {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v136,v135,1);
        }
        if v131._0_8_ != core::ptr::null_mut__ {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v131._8_8_,v131._0_8_,1);
        }
        (**((v133._0_8_ + 0x20) as *mut *mut *const ()))(v134._8_8_,v133._8_8_,v134._0_8_);
        __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtB4_6option6OptionNtNtCsiplOEWqr4uH_10serde_json5value5ValueEECsltTK35yF6pL_14delta_headless(&mut v16);
        if (0x2 as *mut *mut u64) <= v38 {
// label_10192eeb4:
          (*(v39[4] as *mut *const ()))(v20._8_8_,v130,v20._0_8_);
        }
      }
      4 => {
        v41 = *v18[0];
        *v18[0] = v41 + -1;
        LORelease();
        if v41 == 1 {
          DataMemoryBarrier(2,1);
          __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArceE9drop_slowCs3pIKjI4cEDT_11apply_patch(v18);
        }
        if v38 != core::ptr::null_mut__ {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v39,v38,1);
        }
        (**((v20._0_8_ + 0x20) as *mut *mut *const ()))(v35,v20._8_8_,v19);
      }
      5 => {
        if v130 != 0 {
          v62 = &mut v39[1];
          v41 = v130;
          loop {
            if v62[-1] != 0 {
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*v62,v62[-1],1);
            }
            v62 = &mut v62[3];
            v41 -= 1;
            if !(v41 != 0) {
              break;
            }
          }
        }
        if v38 != core::ptr::null_mut__ {
          v143 = (v38 as i64 * 0x18) as *mut *mut u64;
          v144 = v39;
// label_10192efa8:
          v47 = 8;
          /* kuna: unstructured goto to label_10192f3bc */ panic!("kuna: unstructured goto to label_10192f3bc");
        }
      }
      6 => {
        if v38 == 0xffffffffffffffff as *mut *mut u64 {
          /* kuna: unstructured goto to label_10192fc88 */ panic!("kuna: unstructured goto to label_10192fc88");
        }
        v43 = v38 as u64 ^ 0x8000000000000000;
        if 0 <= (v38 as i64) {
          v43 = 3;
        }
        if 2 <= (v43 as i64) { // branch-flip
          if v43 != 2 { // branch-flip
            if v43 != 3 { // branch-flip
// label_10192f1f0:
              (*(v39[4] as *mut *const ()))(v20._8_8_,v130,v20._0_8_);
            }
            else {
              v41 = *(v20._0_8_ as *mut i64);
              *(v20._0_8_ as *mut i64) = v41 + -1;
              LORelease();
              if v41 == 1 {
                DataMemoryBarrier(2,1);
                __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArceE9drop_slowCs3pIKjI4cEDT_11apply_patch(v20);
              }
              __RNvXso_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecINtNtB7_4sync3ArceEENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCsltTK35yF6pL_14delta_headless(&mut v6 as u64 | 8);
              if v38 != core::ptr::null_mut__ {
                __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v39,(v38 as i64) << 4,8);
              }
              if v21 != core::ptr::null_mut__ {
                v41 = *v21;
                *v21 = v41 + -1;
                LORelease();
                if v41 == 1 {
                  DataMemoryBarrier(2,1);
                  v48 = &mut v21;
                  __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArceE9drop_slowCs3pIKjI4cEDT_11apply_patch(v48); // crossjump-dupe
                }
              }
            }
          }
          else {
            v41 = *v39;
            *v39 = v41 + -1;
            LORelease();
            if v41 != 1 { // branch-flip
              v41 = *(v20._0_8_ as *mut i64);
              *(v20._0_8_ as *mut i64) = v41 + -1;
              LORelease();
            }
            else {
              DataMemoryBarrier(2,1);
              __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArceE9drop_slowCs3pIKjI4cEDT_11apply_patch(&mut v39);
              v41 = *(v20._0_8_ as *mut i64);
              *(v20._0_8_ as *mut i64) = v41 + -1;
              LORelease();
            }
            if v41 == 1 {
              DataMemoryBarrier(2,1);
              __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArceE9drop_slowCs3pIKjI4cEDT_11apply_patch(v20);
            }
            if v19 != core::ptr::null_mut__ {
              v41 = *v19;
              *v19 = v41 + -1;
              LORelease();
              if v41 == 1 {
                DataMemoryBarrier(2,1);
                v48 = &mut v19;
                __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArceE9drop_slowCs3pIKjI4cEDT_11apply_patch(v48);
              }
            }
          }
        }
        else if v43 != 0 { // branch-flip
          if v43 != 1 {
            /* kuna: unstructured goto to label_10192f1f0 */ panic!("kuna: unstructured goto to label_10192f1f0");
          }
          v41 = *v39;
          *v39 = v41 + -1;
          LORelease();
          if v41 == 1 {
            DataMemoryBarrier(2,1);
            __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArceE9drop_slowCs3pIKjI4cEDT_11apply_patch(&mut v39);
          }
          if v19 != core::ptr::null_mut__ {
            v41 = *v19;
            *v19 = v41 + -1;
            LORelease();
            if v41 == 1 {
              DataMemoryBarrier(2,1);
              __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArceE9drop_slowCs3pIKjI4cEDT_11apply_patch(&mut v19);
            }
          }
          v41 = *(v20._0_8_ as *mut i64);
          *(v20._0_8_ as *mut i64) = v41 + -1;
          LORelease();
          if v41 == 1 {
            DataMemoryBarrier(2,1);
            v48 = v20 as *mut *mut i64;
            __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArceE9drop_slowCs3pIKjI4cEDT_11apply_patch(v48);
          }
        }
        else {
          v41 = *v39;
          *v39 = v41 + -1;
          LORelease();
          if v41 == 1 {
            DataMemoryBarrier(2,1);
            __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArceE9drop_slowCs3pIKjI4cEDT_11apply_patch(&mut v39);
          }
          if v20._0_8_ as *mut i64 != core::ptr::null_mut__ {
            v41 = *(v20._0_8_ as *mut i64);
            *(v20._0_8_ as *mut i64) = v41 + -1;
            LORelease();
            if v41 != 1 { // branch-flip
              v41 = *v19;
              *v19 = v41 + -1;
              LORelease();
              if v41 == 1 {
                /* kuna: unstructured goto to label_10192fc5c */ panic!("kuna: unstructured goto to label_10192fc5c");
              }
// label_10192f270:
              v41 = *v21;
              *v21 = v41 + -1;
              LORelease();
            }
            else {
              DataMemoryBarrier(2,1);
              __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArceE9drop_slowCs3pIKjI4cEDT_11apply_patch(v20);
              v41 = *v19;
              *v19 = v41 + -1;
              LORelease();
              if v41 != 1 {
                /* kuna: unstructured goto to label_10192f270 */ panic!("kuna: unstructured goto to label_10192f270");
              }
// label_10192fc5c:
              DataMemoryBarrier(2,1);
              __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArceE9drop_slowCs3pIKjI4cEDT_11apply_patch(&mut v19);
              v41 = *v21;
              *v21 = v41 + -1;
              LORelease();
            }
            if v41 == 1 {
              DataMemoryBarrier(2,1);
              v48 = &mut v21;
              __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArceE9drop_slowCs3pIKjI4cEDT_11apply_patch(v48);
            }
          }
        }
// label_10192fc88:
        if v36[0] != core::ptr::null_mut__ {
          v41 = *v36[0];
          *v36[0] = v41 + -1;
          LORelease();
          if v41 == 1 {
            DataMemoryBarrier(2,1);
            __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArceE9drop_slowCs3pIKjI4cEDT_11apply_patch(v36);
          }
          v41 = *v37[0];
          *v37[0] = v41 + -1;
          LORelease();
          if v41 == 1 {
            DataMemoryBarrier(2,1);
            __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArceE9drop_slowCs3pIKjI4cEDT_11apply_patch(v37);
          }
        }
      }
      7 => {
        if (v131._0_8_ != 0xffffffffffffffff as *mut *mut u64 && (v131._0_8_ != core::ptr::null_mut__)) {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v131._8_8_,v131._0_8_,1);
        }
        if v19 != core::ptr::null_mut__ {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v35,v19,1);
        }
        if (0x2 as *mut *mut u64) <= v38 {
          (*(v39[4] as *mut *const ()))(v20._8_8_,v130,v20._0_8_);
        }
        if v11[0] != core::ptr::null_mut__ {
          v41 = *v11[0];
          *v11[0] = v41 + -1;
          LORelease();
          if v41 == 1 {
            DataMemoryBarrier(2,1);
            __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArceE9drop_slowCs3pIKjI4cEDT_11apply_patch(v11);
          }
          v41 = *v12[0];
          *v12[0] = v41 + -1;
          LORelease();
          if v41 == 1 {
            DataMemoryBarrier(2,1);
            __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArceE9drop_slowCs3pIKjI4cEDT_11apply_patch(v12);
          }
        }
        if v13 != core::ptr::null_mut__ {
          v41 = *v13;
          *v13 = v41 + -1;
          LORelease();
          if v41 == 1 {
            DataMemoryBarrier(2,1);
            __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArceE9drop_slowCs3pIKjI4cEDT_11apply_patch(&mut v13);
          }
          v41 = *v14[0];
          *v14[0] = v41 + -1;
          LORelease();
          if v41 == 1 {
            DataMemoryBarrier(2,1);
            __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArceE9drop_slowCs3pIKjI4cEDT_11apply_patch(v14);
          }
        }
      }
      8 => {
        __RNvXso_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtNtCsd3o7nXBhynO_6thread15message_segment29ChangeGuideHighlightBlockStubENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCsltTK35yF6pL_14delta_headless(&mut v6 as u64 | 8);
        if v38 != core::ptr::null_mut__ {
          v41 = 0x98;
          v144 = v39;
          v44 = v38;
// label_10192efa4:
          v143 = (v44 as i64 * v41) as *mut *mut u64;
          /* kuna: unstructured goto to label_10192efa8 */ panic!("kuna: unstructured goto to label_10192efa8");
        }
      }
      9 => {
        if (0x2 as *mut *mut u64) <= v38 {
          (*(v39[4] as *mut *const ()))(v20._8_8_,v130,v20._0_8_);
        }
        v41 = v19 as i64 + -4;
        if v19 <= (0x3 as *mut i64) {
          v41 = 1;
        }
        if (v41 != 0 && ((v41 != 1 || (v19 == 0x3 as *mut i64)))) {
          (*(v35[4] as *mut *const ()))(v131._8_8_,v21,v131._0_8_);
        }
        if v132 != 0 {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v133._0_8_,v132,1);
        }
        if (v134._0_8_ as *mut *mut u64 != 0xffffffffffffffff as *mut *mut u64 && (v134._0_8_ as *mut *mut u64 != core::ptr::null_mut__)) {
          v144 = v134._8_8_ as *mut i64;
          v143 = v134._0_8_ as *mut *mut u64;
          /* kuna: unstructured goto to label_10192f3b8 */ panic!("kuna: unstructured goto to label_10192f3b8");
        }
      }
      0xb => {
        if (v38 != 0xffffffffffffffff as *mut *mut u64 && (v38 != core::ptr::null_mut__)) {
          v144 = v39;
          v143 = v38;
          /* kuna: unstructured goto to label_10192f3b8 */ panic!("kuna: unstructured goto to label_10192f3b8");
        }
      }
      0xc => {
        v41 = *v17[0];
        *v17[0] = v41 + -1;
        LORelease();
        if v41 == 1 {
          DataMemoryBarrier(2,1);
          __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArceE9drop_slowCs3pIKjI4cEDT_11apply_patch(v17);
        }
        v43 = &mut v6 as u64 | 8;
        if v38 != 0xffffffffffffffff as *mut *mut u64 { // branch-flip
          if v38 != core::ptr::null_mut__ {
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v39,v38,1);
          }
          v41 = 0x28;
          v52 = 0x20;
          v59 = 0x30;
          v56 = 0x18;
        }
        else {
          v41 = 0x18;
          v52 = 0x10;
          v59 = 0x20;
          v56 = 8;
        }
        (**((*((v43 + v56) as *mut i64) + 0x20) as *mut *mut *const ()))(*((v43 + v59) as *mut u64),*((v43 + v52) as *mut u64),*((v43 + v41) as *mut u64));
      }
      0xd => {
        if v10 != core::ptr::null_mut__ {
          v41 = *v10;
          *v10 = v41 + -1;
          LORelease();
          if v41 == 1 {
            DataMemoryBarrier(2,1);
            __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArceE9drop_slowCs3pIKjI4cEDT_11apply_patch(&mut v10);
          }
        }
      }
      0xf => {
        if v145 != 0 {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v146,v145,1);
          v43 = CONCAT62(v129,CONCAT11(v128,v6));
        }
        v41 = v43 - 3;
        if v43 <= 2 {
          v41 = 10;
        }
        if 6 <= v41 { // branch-flip
          if 8 <= v41 { // branch-flip
            if v41 != 8 { // branch-flip
              if v41 != 9 {
                if v41 == 10 {
                  v42 = &mut v6;
                  /* kuna: unstructured goto to label_10192ee0c */ panic!("kuna: unstructured goto to label_10192ee0c");
                }
                /* kuna: unstructured goto to label_10192f1d4 */ panic!("kuna: unstructured goto to label_10192f1d4");
              }
            }
            else {
              if v38 != core::ptr::null_mut__ {
                __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v39,v38,1);
              }
              __RNvXso_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtNtCsd3o7nXBhynO_6thread15message_segment22SubthreadMergeConflictENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCsltTK35yF6pL_14delta_headless(v20);
              if v20._0_8_ as *mut i64 != core::ptr::null_mut__ {
                __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v20._8_8_,v20._0_8_ * 0x128,8);
              }
              __RNvXso_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtNtCsd3o7nXBhynO_6thread15message_segment22SubthreadMergeFrontierENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCsltTK35yF6pL_14delta_headless(&mut v35);
              if v35 != core::ptr::null_mut__ {
                v41 = 0x68;
                v144 = v21;
                v44 = v35;
                /* kuna: unstructured goto to label_10192efa4 */ panic!("kuna: unstructured goto to label_10192efa4");
              }
            }
          }
          else if v41 != 6 { // branch-flip
            if v41 != 7 {
              /* kuna: unstructured goto to label_10192f1d4 */ panic!("kuna: unstructured goto to label_10192f1d4");
            }
            if v38 != core::ptr::null_mut__ {
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v39,v38,1);
            }
            __RNvXso_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtNtCsd3o7nXBhynO_6thread15message_segment22SubthreadMergeConflictENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCsltTK35yF6pL_14delta_headless(v20);
            if v20._0_8_ as *mut *mut u64 != core::ptr::null_mut__ {
              v41 = 0x128;
              v144 = v20._8_8_ as *mut i64;
              v44 = v20._0_8_ as *mut *mut u64;
              /* kuna: unstructured goto to label_10192efa4 */ panic!("kuna: unstructured goto to label_10192efa4");
            }
          }
          else {
            if v38 == 0x3 as *mut *mut u64 {
              (*(v39[4] as *mut *const ()))(v20._8_8_,v130,v20._0_8_);
            }
            if v19 == 0x3 as *mut i64 {
              (*(v35[4] as *mut *const ()))(v131._8_8_,v21,v131._0_8_);
            }
          }
        }
        else if 4 <= ((v41 - 2) as u64) {
          if v41 != 0 { // branch-flip
            if v41 != 1 {
              /* kuna: unstructured goto to label_10192f1d4 */ panic!("kuna: unstructured goto to label_10192f1d4");
            }
            if 2 <= v138 {
              (**((v139 + 0x20) as *mut *mut *const ()))(v142,v140,v141);
            }
            if v39 != 0xffffffffffffffff as *mut i64 {
              __RNvXso_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtNtCsd3o7nXBhynO_6thread9subagents20PendingWorktreeMergeENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCsltTK35yF6pL_14delta_headless(&mut v39);
              if v39 != core::ptr::null_mut__ {
                __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v130,v39 as i64 * 200,8);
              }
              if v20._8_8_ != 0 {
                v143 = (v20._8_8_ << 4) as *mut *mut u64;
                v144 = v19;
                /* kuna: unstructured goto to label_10192f3b8 */ panic!("kuna: unstructured goto to label_10192f3b8");
              }
            }
          }
          else if v38 == 0x3 as *mut *mut u64 {
            /* kuna: unstructured goto to label_10192eeb4 */ panic!("kuna: unstructured goto to label_10192eeb4");
          }
        }
      }
      0x10 => {
        if v38 != core::ptr::null_mut__ {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v39,v38,1);
        }
        if (v35 != 0xffffffffffffffff as *mut *mut u64 && (v35 != core::ptr::null_mut__)) {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v21,v35,1);
        }
        if v20._0_8_ as *mut *mut u64 != core::ptr::null_mut__ {
          v144 = v20._8_8_ as *mut i64;
          v143 = v20._0_8_ as *mut *mut u64;
          /* kuna: unstructured goto to label_10192f3b8 */ panic!("kuna: unstructured goto to label_10192f3b8");
        }
      }
      0x11 => {
        v42 = (&mut v6 as u64 | 8) as *mut u8;
// label_10192ee0c:
        __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsd3o7nXBhynO_6thread13landed_change10LandResultECsltTK35yF6pL_14delta_headless(v42);
      }
      _ => {
// label_10192f1d4:
        (*(v38[4] as *mut *const ()))(v20._0_8_,v39,v130);
      }
      
    }
    __RNvMs4_NtCs3D23YHuNlAj_7deltadb6clientNtNtB7_15replica_context14ReplicaContext13next_delta_id(v22,a4);
    __RNvXs0_NtCs3D23YHuNlAj_7deltadb7historyNtB5_14HistoryVersionNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(v23,*((a4 as i64 + 8) as *mut i64) + 0x268);
    (*(*v8 as *mut *const ()))(&mut v24,&mut v25,v65,v66);
    (*(*v9 as *mut *const ()))(&mut v6,&mut v26,v67,v68);
    v27 = *(*a1 as *mut *mut u64);
    v72 = *((*a1 as i64 + 8) as *mut *mut u64);
    v73 = *(a1[1] as *mut *mut u64);
    v74 = *(&mut a1[1][8] as *mut *mut u64);
    v5[1] = v128;
    v5[0] = v6;
    v5._2_6_ = v129;
    v5._8_8_ = v38 as u64;
    v78._8_8_ = v130;
    v78._0_8_ = v39 as u64;
    __RINvMs11_NtCs3D23YHuNlAj_7deltadb7historyINtB7_15HistorySnapshotNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorNtB7_12WorktreeFileE16apply_map_insertB10_B1Z_INtNtB9_4text4TextNtNtB9_5delta7DeltaIdB10_EECsltTK35yF6pL_14delta_headless(*((a4 as i64 + 8) as *mut i64) + 0x248,v22,&mut v27,0);
    v28._0_16_ = dat_107d98df0;
    v41 = __RINvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB6_7HashMapNtNtCs3D23YHuNlAj_7deltadb7history5MapIdINtNtNtNtCs82bWklYMk3w_3std11collections4hash3map7HashMapNtNtCs8Mbv00yxnRz_4core3any6TypeIdINtNtCshxvaOLs88l5_5alloc5boxed3BoxDNtNtNtBS_6client3map6AnyMapEL_EINtNtB2r_4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEEB40_E7get_mutBO_ECsltTK35yF6pL_14delta_headless(*((a4 as i64 + 8) as *mut i64) + 0x2b8,a1);
    if v41 != 0 { // branch-flip
      __RINvMs6_NtCs3fRkGY2FHAU_9hashbrown3rawINtB6_8RawTableTNtNtCs8Mbv00yxnRz_4core3any6TypeIdINtNtCshxvaOLs88l5_5alloc5boxed3BoxDNtNtNtCs3D23YHuNlAj_7deltadb6client3map6AnyMapEL_EEE12remove_entryNCINvNtB8_3map14equivalent_keyBQ_BQ_B1o_E0ECsltTK35yF6pL_14delta_headless(&mut v6,v41,v28._8_8_ * 0x517cc1b727220a95,v28);
      v62 = v39;
      if v39 == core::ptr::null_mut__ {
        /* kuna: unstructured goto to label_10192fcec */ panic!("kuna: unstructured goto to label_10192fcec");
      }
      v41 = v130;
      v64 = (**((v130 + 0x20) as *mut *mut *const ()))(v39);
      v63 = SUB168(v64,0);
      (**((SUB168(v64,8) + 0x18) as *mut *mut *const ()))(&mut v6);
      if v38 != 0xbf685dec7759f655 as *mut *mut u64 || CONCAT62(v129,CONCAT11(v128,v6)) != 0xa600e41e70896b9 {
        /* kuna: unstructured goto to label_10192fd04 */ panic!("kuna: unstructured goto to label_10192fd04");
      }
      v33 = v8;
      v79 = v65;
      v80 = v66;
      v30 = v25;
      v81 = v9;
      v82 = v67;
      v83 = v68;
      v84 = v26;
      v92 = *(&mut a2[0x40] as *mut u64);
      v93 = *(&mut a2[0x48] as *mut u64);
      v94 = *(&mut a2[0x50] as *mut u64);
      v95 = *(&mut a2[0x58] as *mut u64);
      v96 = *(&mut a2[0x60] as *mut u64);
      v97 = *(&mut a2[0x68] as *mut u64);
      v98 = *(&mut a2[0x70] as *mut u64);
      v99 = *(&mut a2[0x78] as *mut u64);
      v32 = *(a2 as *mut u64);
      v85 = *(&mut a2[8] as *mut u64);
      v86 = *(&mut a2[0x10] as *mut u64);
      v87 = *(&mut a2[0x18] as *mut u64);
      v88 = *(&mut a2[0x20] as *mut u64);
      v89 = *(&mut a2[0x28] as *mut u64);
      v90 = *(&mut a2[0x30] as *mut u64);
      v91 = *(&mut a2[0x38] as *mut u64);
      memcpy(v29,a3,0x730);
      v21 = *(&mut a2[0x40] as *mut *mut i64);
      v131._0_8_ = *(&mut a2[0x48] as *mut *mut *mut u64);
      v131._8_8_ = *(&mut a2[0x50] as *mut *mut i64);
      v132 = *(&mut a2[0x58] as *mut i64);
      v133._0_16_ = *(&mut a2[0x60] as *mut [u8; 16]);
      v134._0_16_ = *(&mut a2[0x70] as *mut [u8; 16]);
      v47 = *(a2 as *mut u64);
      v38 = *(&mut a2[8] as *mut *mut *mut u64);
      v39 = *(&mut a2[0x10] as *mut *mut i64);
      v130 = *(&mut a2[0x18] as *mut i64);
      v129 = ((v47 as u64) >> 0x10) as [u8; 6];
      v128 = ((v47 as u64) >> 8) as u8;
      v6 = v47 as u8;
      v20._0_16_ = *(&mut a2[0x20] as *mut [u8; 16]);
      v35 = SUB168(*(&mut a2[0x30] as *mut [u8; 16]),8);
      v19 = SUB168(*(&mut a2[0x30] as *mut [u8; 16]),0);
      (*(*v33 as *mut *const ()))(&mut v7,&mut v30,v79,v80);
      __RNvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB5_7HashMapNtNtCs3D23YHuNlAj_7deltadb13buffer_anchor12BufferAnchorNtNtCs4z3ic4TTpvl_5bytes5bytes5BytesINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE6insertCsltTK35yF6pL_14delta_headless(&mut v31,&mut v63[5],&mut v6,&mut v7);
      if v31 != 0 {
        (**((v31 + 0x20) as *mut *mut *const ()))(v103,v100,CONCAT71(v102,v101));
      }
      v52 = *v63;
      v3 = *((v52 + 0x10) as *mut u32);
      while v3 & 1 == 0 {
        v3 = *((v52 + 0x6228) as *mut u32);
        if v3 == 0 {
          /* kuna: unstructured goto to label_10192f60c */ panic!("kuna: unstructured goto to label_10192f60c");
        }
        v52 = *(&mut ((v52 + 0x6228) as *mut u32)[v3 as u64 * 2] as *mut i64);
        v3 = *((v52 + 0x10) as *mut u32);
      }
      if *((v52 + 0x20) as *mut u32) == 0 {
// label_10192f60c:
        v163._8_8_ = v79 as u64;
        v163._0_8_ = v33 as u64;
        v164._8_8_ = v30;
        v164._0_8_ = v80;
        v155 = *(&mut a2[0x40] as *mut u64);
        v156 = *(&mut a2[0x48] as *mut u64);
        v157 = *(&mut a2[0x50] as *mut u64);
        v158 = *(&mut a2[0x58] as *mut u64);
        v159 = *(&mut a2[0x60] as *mut u64);
        v160 = *(&mut a2[0x68] as *mut u64);
        v161 = *(&mut a2[0x70] as *mut u64);
        v162 = *(&mut a2[0x78] as *mut u64);
        v147 = *(a2 as *mut u64);
        v148 = *(&mut a2[8] as *mut u64);
        v149 = *(&mut a2[0x10] as *mut u64);
        v150 = *(&mut a2[0x18] as *mut u64);
        v151 = *(&mut a2[0x20] as *mut u64);
        v152 = *(&mut a2[0x28] as *mut u64);
        v153 = *(&mut a2[0x30] as *mut u64);
        v154 = *(&mut a2[0x38] as *mut u64);
        memcpy(&mut v6,v29,0x730);
        v165._8_8_ = v82;
        v165._0_8_ = v81 as u64;
        v4._8_8_ = v84;
        v4._0_8_ = v83;
        __RNvMso_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_5BTreeINtNtNtCs3D23YHuNlAj_7deltadb6client3map15OrderedMapEntryNtNtB13_13buffer_anchor12BufferAnchorNtNtCsd3o7nXBhynO_6thread15message_segment14MessageSegmentNtNtB2w_16transcript_index17TranscriptSummaryENtNtB7_9allocator11RcAllocatorE9push_withCsltTK35yF6pL_14delta_headless(v63,&mut v6,1);
        *a0 = 0xffffffffffffffff;
// label_10192f684:
        v52 = __RINvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB6_7HashMapNtNtCs3D23YHuNlAj_7deltadb7history5MapIdINtNtNtNtCs82bWklYMk3w_3std11collections4hash3map7HashMapNtNtCs8Mbv00yxnRz_4core3any6TypeIdINtNtCshxvaOLs88l5_5alloc5boxed3BoxDNtNtNtBS_6client3map6AnyMapEL_EINtNtB2r_4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEEB40_E7get_mutBO_ECsltTK35yF6pL_14delta_headless(*((a4 as i64 + 8) as *mut i64) + 0x2b8,a1);
        if v52 == 0 {
          /* kuna: unstructured goto to label_10192fd1c */ panic!("kuna: unstructured goto to label_10192fd1c");
        }
        v38 = SUB168(v28._0_16_,8);
        v129 = SUB166(v28._0_16_,2);
        v128 = SUB161(v28._0_16_,1);
        v6 = SUB161(v28._0_16_,0);
        v64 = __RNvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB5_7HashMapNtNtCs8Mbv00yxnRz_4core3any6TypeIdINtNtCshxvaOLs88l5_5alloc5boxed3BoxDNtNtNtCs3D23YHuNlAj_7deltadb6client3map6AnyMapEL_EINtNtBR_4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE6insertCsltTK35yF6pL_14delta_headless(v52,&mut v6,v62,v41);
        v49 = SUB168(v64,8);
        if SUB168(v64,0) != 0 {
          if *v49 as *mut *const () != core::ptr::null_mut__ {
            (*(*v49 as *mut *const ()))();
          }
          if v49[1] != 0 {
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(SUB168(v64,0),v49[1],v49[2]);
          }
        }
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
        v44 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x110,8) as *mut *mut u64;
        if v44 != core::ptr::null_mut__ {
          v44[5] = v24;
          v44[6] = v75;
          v44[7] = v76;
          v44[8] = v77;
          v44[9] = v5._0_8_ as *mut u64;
          v44[10] = v5._8_8_ as *mut u64;
          v44[0xb] = v78._0_8_ as *mut u64;
          v44[0xc] = v78._8_8_ as *mut u64;
          v44[1] = v27;
          v44[2] = v72;
          v44[3] = v73;
          v44[4] = v74;
          v130 = v22[0];
          v19 = v69;
          v131._0_16_ = v70._0_16_;
          *v44 = 0x8000000000000006 as *mut u64;
          v21 = SUB168(v23._0_16_,8);
          v35 = SUB168(v23._0_16_,0);
          v129 = 0;
          v128 = 0;
          v6 = 0x1;
          v38 = v44;
          v132 = v71;
          v39 = 0x1 as *mut i64;
          __RNvMs4_NtCs3D23YHuNlAj_7deltadb6clientNtNtB7_15replica_context14ReplicaContext12record_delta(a4,&mut v6);
          v41 = __RINvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB6_7HashMapNtNtCs3D23YHuNlAj_7deltadb7history5MapIdNtNtBS_6client12MapObserversINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE7get_mutBO_ECsltTK35yF6pL_14delta_headless(*((a4 as i64 + 8) as *mut i64) + 0x2f8,a1);
          if v41 != 0 {
            __RNvMsx_NtCs3D23YHuNlAj_7deltadb6clientNtB5_12MapObservers4emit(v41);
          }
          v126._0_16_ = *a1;
          v127._0_16_ = a1[1];
          v7 = 1;
          __RNvMsv_NtCs3D23YHuNlAj_7deltadb6clientNtB5_8Timeline13publish_write(*((a4 as i64 + 8) as *mut u64),&mut v7);
          return;
        }
        /* kuna: unstructured goto to label_10192fd34 */ panic!("kuna: unstructured goto to label_10192fd34");
      }
      v53 = (v52 + *((v52 + 0x20) as *mut u32) as u64 * 0x7f0) as *mut u64;
      if v53 == 0x7c0 as *mut u64 {
        /* kuna: unstructured goto to label_10192f60c */ panic!("kuna: unstructured goto to label_10192f60c");
      }
      v43 = __RNvXsK_NtCs3D23YHuNlAj_7deltadb6clientNtNtB7_13buffer_anchor12BufferAnchorNtNtB5_3map10OrderedKey6cmp_in(&mut v32,&mut v53[-0x12],a4);
      if v43 & 0xff != 0 { // branch-flip
        v1 = v43 as u8;
        v60 = v100;
      }
      else {
        v45 = *v53;
        v52 = v80 - v45;
        v43 = v80;
        if v45 <= v80 {
          v43 = v45;
        }
        v40 = memcmp(v79,v53[-1] as *mut (),v43);
        if v40 != 0 {
          v52 = v40 as i64;
        }
        v1 = 0 < v52;
        v60 = v100;
        if v52 <= -1 {
          v1 = 0xff;
        }
      }
      v100 = v60;
      if 0x1 <= v1 {
        /* kuna: unstructured goto to label_10192f60c */ panic!("kuna: unstructured goto to label_10192f60c");
      }
      v100 = v63[4] as *mut i64;
      if v63[1] == 0 {
        v31 = 1;
        if v100 == core::ptr::null_mut__ {
          v31 = 2;
        }
// label_10192f834:
        v125 = 0;
        v113 = 0xff;
        v118 = 0xff;
        v108 = 0xfffffffffffffffe;
        v38 = &mut v33;
        v129 = ((&mut v32 as u64) >> 0x10) as [u8; 6];
        v128 = ((&mut v32 as u64) >> 8) as u8;
        v6 = &mut v32 as u8;
        v53 = &mut v31;
        v124 = v63;
        __RINvMsr_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB6_14BTreeCursorMutINtNtNtCs3D23YHuNlAj_7deltadb6client3map15OrderedMapEntryNtNtB1e_13buffer_anchor12BufferAnchorNtNtCsd3o7nXBhynO_6thread15message_segment14MessageSegmentNtNtB2H_16transcript_index17TranscriptSummaryEINtB1a_12LastEntryKeyB22_ENtNtB8_9allocator11RcAllocatorE9seek_withINtB1a_17OrderedMapSeekKeyB22_ENtNtB1e_15replica_context14ReplicaContextECsltTK35yF6pL_14delta_headless(&mut v31,&mut v6,0,a4);
        v43 = v125 as u64;
        if v125 != 0 {
          v53 = v34;
          v52 = v43 << 3;
          v57 = v53;
          v60 = v124;
          loop {
            v59 = *v60;
            v58 = &mut v57[1];
            v45 = *v57;
            v63 = v124;
            if *((v59 + 0x10) as *mut u32) & 1 != 0 {
              /* kuna: unstructured goto to label_10192f8ec */ panic!("kuna: unstructured goto to label_10192f8ec");
            }
            v50 = *((v59 + 0x6228) as *mut u32) as u64;
            if v50 <= v45 {
              /* kuna: unstructured goto to label_10192fd58 */ panic!("kuna: unstructured goto to label_10192fd58");
            }
            v60 = (v59 + v45 * 8 + 0x6230) as *mut i64;
            v52 -= 8;
            v57 = v58;
            if !(v52 != 0) {
              break;
            }
          }
        }
        v45 = __RNvNtCs8Mbv00yxnRz_4core9panicking5panic(_internal_error__entered_unreachable_codea_B_tree_cannot_use_both_parent_tracker_kindsinternal_error__entered_unreachable_code__ascend_to_only_finds_internal_nodesinode_is_not_a_filestored_worktree_text_snapshot_is_validfile_is_binarycalled__Result::unwrap____on_an__Err__valueBTreeCursor::start_called_before_initializationRightinternal_error__entered_unreachable_code__nested_siblings_descend_from_internal_nodesOverlappingIndices_,0x28,0x1095c75d8);
        v59 = v61;
// label_10192f8ec:
        if ((*((v59 + 0x20) as *mut u32) <= v45 || (v59 = v59 + v45 * 0x7f0, *((v59 + 0x7f0) as *mut u64) != v80)) || (v46 = *((v59 + 0x7e8) as *mut *mut ()), memcmp(v46,v79,v80) != 0)) {
          v163._8_8_ = v79 as u64;
          v163._0_8_ = v33 as u64;
          v164._8_8_ = v30;
          v164._0_8_ = v80;
          v155 = v92;
          v156 = v93;
          v157 = v94;
          v158 = v95;
          v159 = v96;
          v160 = v97;
          v161 = v98;
          v162 = v99;
          v147 = v32;
          v148 = v85;
          v149 = v86;
          v150 = v87;
          v151 = v88;
          v152 = v89;
          v153 = v90;
          v154 = v91;
          memcpy(&mut v6,v29,0x730);
          v165._8_8_ = v82;
          v165._0_8_ = v81 as u64;
          v4._8_8_ = v84;
          v4._0_8_ = v83;
          __RINvMsr_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB6_14BTreeCursorMutINtNtNtCs3D23YHuNlAj_7deltadb6client3map15OrderedMapEntryNtNtB1e_13buffer_anchor12BufferAnchorNtNtCsd3o7nXBhynO_6thread15message_segment14MessageSegmentNtNtB2H_16transcript_index17TranscriptSummaryEINtB1a_12LastEntryKeyB22_ENtNtB8_9allocator11RcAllocatorE11extend_withAB17_j1_ECsltTK35yF6pL_14delta_headless(&mut v31,&mut v6,1);
          *a0 = 0xffffffffffffffff;
          if v113 != 0xff {
            (**((v114 + 0x20) as *mut *mut *const ()))(v117,v115,v116);
          }
          if v118 != 0xff {
            (**((v120 + 0x20) as *mut *mut *const ()))(v123,v121,v122);
          }
          v43 = v108;
          if v108 != 0xfffffffffffffffe {
            if v101 != 0xff {
              (**((v104 + 0x20) as *mut *mut *const ()))(v107,v105,v106);
            }
            if (v43 != 0xffffffffffffffff && (2 <= v43)) {
              v54 = *((v109 + 0x20) as *mut *mut *const ());
              (*v54)(v112,v110,v111); // crossjump-dupe
            }
          }
        }
        else {
          v7 = -1;
          v165._0_8_ = &mut v7 as u64;
          memcpy(&mut v6,v29,0x730);
          v155 = v92;
          v156 = v93;
          v157 = v94;
          v158 = v95;
          v159 = v96;
          v160 = v97;
          v161 = v98;
          v162 = v99;
          v147 = v32;
          v148 = v85;
          v149 = v86;
          v150 = v87;
          v151 = v88;
          v152 = v89;
          v153 = v90;
          v154 = v91;
          v163._8_8_ = v82;
          v163._0_8_ = v81 as u64;
          v164._8_8_ = v84;
          v164._0_8_ = v83;
          v47 = __RNvXs7_NtCs2EvyNBZUBuT_17delta_collections9allocatorINtB5_6RcNodeINtNtB7_5btree9BTreeNodeINtNtNtCs3D23YHuNlAj_7deltadb6client3map15OrderedMapEntryNtNtB1w_13buffer_anchor12BufferAnchorNtNtCsd3o7nXBhynO_6thread15message_segment14MessageSegmentNtNtB2Z_16transcript_index17TranscriptSummaryENtB5_11RcAllocatorEEINtB5_4NodeB11_E8make_mutCsltTK35yF6pL_14delta_headless(v63);
          v57 = core::ptr::null_mut__;
          if v31 != 2 {
            v57 = &mut v31;
          }
          __RINvMsa_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB6_9BTreeNodeINtNtNtCs3D23YHuNlAj_7deltadb6client3map15OrderedMapEntryNtNtB18_13buffer_anchor12BufferAnchorNtNtCsd3o7nXBhynO_6thread15message_segment14MessageSegmentNtNtB2B_16transcript_index17TranscriptSummaryENtNtB8_9allocator11RcAllocatorE11update_withNCNvMsC_B14_INtB14_15OrderedTypedMapB1W_B2x_B3t_E12insert_entrys0_0ECsltTK35yF6pL_14delta_headless(v47,v53,v43,&mut v6,1,v57);
          memcpy(a0,&mut v7,0x730);
          if v113 != 0xff {
            (**((v114 + 0x20) as *mut *mut *const ()))(v117,v115,v116);
          }
          if v118 != 0xff {
            (**((v120 + 0x20) as *mut *mut *const ()))(v123,v121,v122);
          }
          v43 = v108;
          if v108 != 0xfffffffffffffffe {
            if v101 != 0xff {
              (**((v104 + 0x20) as *mut *mut *const ()))(v107,v105,v106);
            }
            if (v43 != 0xffffffffffffffff && (2 <= v43)) {
              (**((v109 + 0x20) as *mut *mut *const ()))(v112,v110,v111);
            }
          }
          v54 = v33[4] as *mut *const ();
          v112 = v30;
          v110 = v79;
          v111 = v80;
          (*v54)(v112,v110,v111);
        }
        /* kuna: unstructured goto to label_10192f684 */ panic!("kuna: unstructured goto to label_10192f684");
      }
      v2 = v100 == core::ptr::null_mut__;
      v100 = v60;
      if v2 {
        v31 = 0;
        v100 = &mut v63[1];
        /* kuna: unstructured goto to label_10192f834 */ panic!("kuna: unstructured goto to label_10192f834");
      }
    }
    else {
      __RNvNtCs8Mbv00yxnRz_4core6option13expect_failed(_typed_map_not_presenttyped_map_view_not_presentmap_type_mismatchArc_counter_overflowFragmentIdinsertion_idoffsetScratchStartbuffer_idEndfragment_iddestination_and_source_slices_have_different_lengthsInternalMalfunctionDatabaseBusyDatabaseLockedOutOfMemoryOperationInterruptedSystemIoFailureDatabaseCorruptCannotOpenFileLockingProtocolFailedSchemaChangedTooBigConstraintViolationTypeMismatchApiMisuseNoLargeFileSupportAuthorizationForStatementDeniedParameterOutOfRangeNotADatabaseUnknownSqliteFailureSqliteSingleThreadedModeFromSqlConversionFailureIntegralValueOutOfRangeUtf8ErrorInvalidParameterNameInvalidPathExecuteReturnedResultsQueryReturnedNoRowsQueryReturnedMoreThanOneRowInvalidColumnIndexInvalidColumnNameInvalidColumnTypeStatementChangedRowsToSqlConversionFailureInvalidQueryUnwindingPanicMultipleStatementInvalidParameterCountSqlInputErrorerrormsgsqlInvalidDatabaseIndexIntegerErrorOrderedMapKeykeykey_bytesLastEntryKey__extended_codeInsertionIdis_base_,0x15,0x1095c8fb8);
// label_10192fcec:
      __RNvNtCs8Mbv00yxnRz_4core6option13expect_failed(_typed_map_view_not_presentmap_type_mismatchArc_counter_overflowFragmentIdinsertion_idoffsetScratchStartbuffer_idEndfragment_iddestination_and_source_slices_have_different_lengthsInternalMalfunctionDatabaseBusyDatabaseLockedOutOfMemoryOperationInterruptedSystemIoFailureDatabaseCorruptCannotOpenFileLockingProtocolFailedSchemaChangedTooBigConstraintViolationTypeMismatchApiMisuseNoLargeFileSupportAuthorizationForStatementDeniedParameterOutOfRangeNotADatabaseUnknownSqliteFailureSqliteSingleThreadedModeFromSqlConversionFailureIntegralValueOutOfRangeUtf8ErrorInvalidParameterNameInvalidPathExecuteReturnedResultsQueryReturnedNoRowsQueryReturnedMoreThanOneRowInvalidColumnIndexInvalidColumnNameInvalidColumnTypeStatementChangedRowsToSqlConversionFailureInvalidQueryUnwindingPanicMultipleStatementInvalidParameterCountSqlInputErrorerrormsgsqlInvalidDatabaseIndexIntegerErrorOrderedMapKeykeykey_bytesLastEntryKey__extended_codeInsertionIdis_base_,0x1a,0x1095c8fd0);
// label_10192fd04:
      __RNvNtCs8Mbv00yxnRz_4core6option13expect_failed(_ordered_map_type_mismatchtyped_map_not_presenttyped_map_view_not_presentmap_type_mismatchArc_counter_overflowFragmentIdinsertion_idoffsetScratchStartbuffer_idEndfragment_iddestination_and_source_slices_have_different_lengthsInternalMalfunctionDatabaseBusyDatabaseLockedOutOfMemoryOperationInterruptedSystemIoFailureDatabaseCorruptCannotOpenFileLockingProtocolFailedSchemaChangedTooBigConstraintViolationTypeMismatchApiMisuseNoLargeFileSupportAuthorizationForStatementDeniedParameterOutOfRangeNotADatabaseUnknownSqliteFailureSqliteSingleThreadedModeFromSqlConversionFailureIntegralValueOutOfRangeUtf8ErrorInvalidParameterNameInvalidPathExecuteReturnedResultsQueryReturnedNoRowsQueryReturnedMoreThanOneRowInvalidColumnIndexInvalidColumnNameInvalidColumnTypeStatementChangedRowsToSqlConversionFailureInvalidQueryUnwindingPanicMultipleStatementInvalidParameterCountSqlInputErrorerrormsgsqlInvalidDatabaseIndexIntegerErrorOrderedMapKeykeykey_bytesLastEntryKey__extended_codeInsertionIdis_base_,0x19,0x1095c8fe8);
// label_10192fd1c:
      __RNvNtCs8Mbv00yxnRz_4core6option13expect_failed(_typed_map_not_presenttyped_map_view_not_presentmap_type_mismatchArc_counter_overflowFragmentIdinsertion_idoffsetScratchStartbuffer_idEndfragment_iddestination_and_source_slices_have_different_lengthsInternalMalfunctionDatabaseBusyDatabaseLockedOutOfMemoryOperationInterruptedSystemIoFailureDatabaseCorruptCannotOpenFileLockingProtocolFailedSchemaChangedTooBigConstraintViolationTypeMismatchApiMisuseNoLargeFileSupportAuthorizationForStatementDeniedParameterOutOfRangeNotADatabaseUnknownSqliteFailureSqliteSingleThreadedModeFromSqlConversionFailureIntegralValueOutOfRangeUtf8ErrorInvalidParameterNameInvalidPathExecuteReturnedResultsQueryReturnedNoRowsQueryReturnedMoreThanOneRowInvalidColumnIndexInvalidColumnNameInvalidColumnTypeStatementChangedRowsToSqlConversionFailureInvalidQueryUnwindingPanicMultipleStatementInvalidParameterCountSqlInputErrorerrormsgsqlInvalidDatabaseIndexIntegerErrorOrderedMapKeykeykey_bytesLastEntryKey__extended_codeInsertionIdis_base_,0x15,0x1095c9000);
// label_10192fd34:
      __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x110);
    }
    v64 = __RNvNtCs8Mbv00yxnRz_4core9panicking9panic_fmt(_a_B_tree_cannot_use_both_parent_tracker_kindsinternal_error__entered_unreachable_code__ascend_to_only_finds_internal_nodesinode_is_not_a_filestored_worktree_text_snapshot_is_validfile_is_binarycalled__Result::unwrap____on_an__Err__valueBTreeCursor::start_called_before_initializationRightinternal_error__entered_unreachable_code__nested_siblings_descend_from_internal_nodesOverlappingIndices_,0x5b,0x1095c5e88);
    v50 = SUB168(v64,8);
    v45 = SUB168(v64,0);
// label_10192fd58:
    v41 = __RNvNtCs8Mbv00yxnRz_4core9panicking18panic_bounds_check(v45,v50,0x1095c75c0);
  }
  if v7 != 0 {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v126._0_8_,v7,1);
  }
// label_10192fd7c:
  loop {
    v7 = v41;
    v41 = __RNvNtCs8Mbv00yxnRz_4core6result13unwrap_failed(_serialization_failed_,0x14,&mut v7,0x1095c8f00,0x1095c8f88);
// label_10192fda4:
    if v7 != 0 {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v126._0_8_,v7,1);
    }
// label_10192fdbc:
    v7 = v41;
    __RNvNtCs8Mbv00yxnRz_4core6result13unwrap_failed(_serialization_failed_,0x14,&mut v7,0x1095c8f00,0x1095c8fa0);
    v41 = v55;
  }
}