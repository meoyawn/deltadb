// Kuna 1.906 unsafe Rust pseudocode, not original or necessarily buildable source.
// Binary SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// Address: 0x105091400
// Symbol: __RNvNtCsd3o7nXBhynO_6thread18legacy_suppression8classify
// Demangled: thread::legacy_suppression::classify

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvNtCsd3o7nXBhynO_6thread18legacy_suppression8classify(mut a0: *mut u64, mut a1: i64, mut a2: u64)
{
  let mut v1: *mut i64; // stack - 0x3b18 | x23 | x8
  let mut v2: *mut u64; // x8
  let mut v3: u64; // x11
  let mut v4: i64; // x24
  let mut v5: u8; // w22
  let mut v6: u32; // s0 | w11
  let mut v7: [u8; 16]; // q1 | stack - 0x3658 | stack - 0x3660
  let mut v8: [u8; 16]; // q0 | q2 | stack - 0x364f | stack - 0x3650
  let mut v9: [u8; 16]; // q0 | stack - 0x19c | stack - 0x1a0 | stack - 0x1d0 | stack - 0x3400 | x8
  let mut v10: [u8; 16]; // d0 | q0 | stack - 0x19c | stack - 0x1a0 | stack - 0x3400 | stack - 0x3680 | x8
  let mut v11: [u8; 16]; // q0 | stack - 0x33ff | stack - 0x3b60 | x1:x0
  let mut v12: *mut u8; // stack - 0x1a0 | stack - 0x1c0 | stack - 0x3670 | x19 | x21 | x22 | x8
  let mut v13: bool; // tmp
  let mut v14: i64; // stack - 0x33f8 | stack - 0x3b08 | x23 | x9
  let mut v15: [u8; 408]; // stack - 0x3ad0
  let mut v16: i64; // stack - 0x35c8 | w8 | x20 | x8 | x9
  let mut v17: u8; // stack - 0x3400
  let mut v18: u32; // stack - 0x1a0 | w8 | w9
  let mut v19: [u64; 31]; // stack - 0x3578
  let mut v20: [u64; 16]; // stack - 0x3480
  let mut v21: i64; // stack - 0x33f7
  let mut v22: [u8; 8]; // q0 | stack - 0x1b0 | stack - 0x33f8 | stack - 0x33ff | stack - 0x3400 | stack - 0x3b08 | x23 | x8 | x9
  let mut v23: [u8; 4]; // stack - 0x33f0 | stack - 0x33f3
  let mut v24: u32; // stack - 0x33ef | w8
  let mut v25: [u8; 17]; // stack - 0x71
  let mut v26: u64; // q1 | stack - 0x3668 | x8
  let mut v27: u64; // q0 | q1 | stack - 0x33e8 | w8 | x10
  let mut v28: [i64; 3]; // stack - 0x3930 | x9
  let mut v29: [u8; 8]; // stack - 0x3938
  let mut v30: i64; // stack - 0x1b8 | stack - 0x33f0 | x8 | x9
  let mut v31: [u8; 16]; // d0 | q0 | stack - 0x33e0
  let mut v32: bool; // tmpzr | zr
  let mut v33: i32; // w0
  let mut v34: u64; // q1 | stack - 0x33e8 | stack - 0x35b8 | stack - 0x3b08 | x0 | x1 | x10 | x11 | x13 | x19 | x20 | x21 | x23 | x8 | x9
  let mut v35: i64; // stack - 0x3b28 | x0 | x21 | x22 | x24 | x27
  let mut v36: *mut u64; // x0 | x10 | x13 | x8
  let mut v37: u64; // x0 | x11 | x20 | x8
  let mut v38: i64; // x0 | x8
  let mut v39: *mut [u8; 16]; // stack - 0x35c0 | stack - 0x3b20 | stack - 0x3b30 | x0 | x10 | x11 | x13 | x14 | x19 | x26 | x8 | x9
  let mut v40: i64; // stack - 0x3ae0 | stack - 0x3b38 | stack - 0x3b48 | x0 | x1 | x20 | x8 | x9
  let mut v41: u64; // x1 | x12 | x15 | x20 | x21 | x28 | x8 | x9
  let mut v42: *mut i64; // stack - 0x198 | stack - 0x1c8 | x20 | x8
  let mut v43: u64; // x8
  let mut v44: u32; // w9
  let mut v45: u64; // stack - 0x3658 | x1 | x11 | x12 | x15 | x19 | x28 | x8 | x9
  let mut v46: u64; // stack - 0x35b8 | stack - 0x3b08 | x19 | x21 | x8 | x9
  let mut v47: u64; // stack - 0x35b8 | stack - 0x3658 | stack - 0x3b08 | x19 | x21 | x8 | x9
  let mut v48: u64; // stack - 0x35b8 | stack - 0x3b08 | x13 | x15 | x19 | x20 | x21 | x8 | x9
  let mut v49: *mut i64; // x10 | x11 | x8 | x9
  let mut v50: u32; // w10 | w8
  let mut v51: *mut [u8; 16]; // x10
  let mut v52: *mut [u8; 16]; // x10
  let mut v53: i64; // stack - 0x1a8 | stack - 0x3ae0 | stack - 0x3b10 | stack - 0x3b38 | stack - 0x3b48 | x0 | x1 | x11 | x20 | x21 | x8 | x9
  let mut v54: *mut u64; // x10 | x11
  let mut v55: *mut u64; // x11
  let mut v56: *mut [u8; 16]; // stack - 0x35c0 | stack - 0x3b30 | x0 | x11 | x14 | x19 | x26 | x9
  let mut v57: *mut u32; // stack - 0x3af0 | stack - 0x3b00 | x11 | x12 | x8
  let mut v58: i64; // x10 | x11 | x8
  let mut v59: *mut u32; // stack - 0x3ae8 | stack - 0x3af0 | x11 | x12 | x13 | x8 | x9
  let mut v60: u64; // x13
  let mut v61: *mut u32; // stack - 0x3ae8 | stack - 0x3af8 | x10 | x12 | x13 | x9
  let mut v62: u64; // stack - 0x35b8 | stack - 0x3b08 | x19 | x21 | x8 | x9
  let mut v63: i64; // x21
  let mut v64: u64; // x1 | x23
  let mut v65: i64; // stack - 0x33f8 | stack - 0x3b08 | x11 | x23 | x8 | x9
  let mut v66: *mut u8; // x25
  let mut v67: *mut u8; // x27
  let mut v68: *mut u64; // stack - 0x3b08 | x0 | x1 | x11 | x28
  let mut v69: u64; // d0 | d2 | stack - 0x33e0
  let mut v70: u8; // h0
  let mut v71: u8; // s0
  let mut v72: u8; // s0
  let mut v73: u64; // d0 | d1 | q0 | stack - 0x33f0 | stack - 0x3400
  let mut v74: u64; // q0 | stack - 0x33f8
  let mut v75: u64; // q0 | q2 | stack - 0x33d8
  let mut v76: u64; // d1 | stack - 0x33f0
  let mut v77: u64; // q1 | q3 | stack - 0x33c8
  let mut v78: [u8; 16]; // q3 | stack - 0x35e0
  let mut v79: i64; // stack - 0x35c8 | stack - 0x3b40 | x20 | x8
  let mut v80: i64; // stack - 0x3b38 | x20
  let mut v81: *mut [u8; 16]; // stack - 0x35c0 | stack - 0x3b20 | stack - 0x3b30 | x0 | x11 | x13 | x14 | x19 | x26 | x9
  let mut v82: i64; // stack - 0x3b28 | x0 | x21 | x22
  let mut v83: *mut [u8; 16]; // stack - 0x3b20 | x0 | x13 | x19 | x9
  let mut v84: *mut u64; // stack - 0x3b08 | x11 | x28
  let mut v85: *mut u32; // stack - 0x3b00 | x11 | x8
  let mut v86: *mut u32; // stack - 0x3af8 | x10 | x13
  let mut v87: *mut u32; // stack - 0x3af0 | x11 | x12 | x8
  let mut v88: *mut u32; // stack - 0x3ae8 | x12 | x13 | x9
  let mut v89: *mut i64; // stack - 0x198 | stack - 0x3918 | x8
  let mut v90: *mut u8; // d1 | stack - 0x190 | stack - 0x33f0 | stack - 0x3670 | x19 | x21 | x22 | x8
  let mut v91: i64; // stack - 0x3660 | x8
  let mut v92: u64; // stack - 0x3658 | x1 | x19 | x8
  let mut v93: u8; // stack - 0x3650 | w8
  let mut v94: [u8; 15]; // stack - 0x364f
  let mut v95: u64; // d0 | stack - 0x3640
  let mut v96: u64; // q0 | stack - 0x3638
  let mut v97: u64; // d1 | stack - 0x3630
  let mut v98: u64; // q1 | stack - 0x3628
  let mut v99: u64; // d1 | stack - 0x3620
  let mut v100: u64; // q1 | stack - 0x3618
  let mut v101: u64; // d0 | stack - 0x3610
  let mut v102: u64; // q0 | stack - 0x3608
  let mut v103: u64; // d0 | stack - 0x3600
  let mut v104: u64; // q0 | stack - 0x35f8
  let mut v105: u64; // d1 | stack - 0x35f0
  let mut v106: u64; // q1 | stack - 0x35e8
  let mut v107: [u8; 16]; // d0 | q0 | q3 | stack - 0x35e0
  let mut v108: *mut [u8; 16]; // stack - 0x35c0 | stack - 0x3b30 | x0 | x10 | x11 | x14 | x26 | x8 | x9
  let mut v109: u64; // stack - 0x35b8 | x0 | x10 | x21 | x8
  let mut v110: u32; // stack - 0x35b0
  let mut v111: u32; // stack - 0x35ac
  let mut v112: u64; // stack - 0x35a8
  let mut v113: [u8; 3]; // stack - 0x33eb
  let mut v114: [u8; 16]; // q0 | q1 | stack - 0x33d0
  let mut v115: u64; // d0 | stack - 0x33c0
  let mut v116: u64; // q0 | stack - 0x33b8
  let mut v117: u64; // d0 | d1 | stack - 0x33b0
  let mut v118: u64; // q0 | q1 | stack - 0x33a8
  let mut v119: u64; // d0 | stack - 0x33a0
  let mut v120: u64; // q0 | stack - 0x3398
  let mut v121: u64; // d0 | d1 | stack - 0x3390
  let mut v122: u64; // q0 | q1 | stack - 0x3388
  let mut v123: *mut u8; // stack - 0x32e0 | x19 | x8
  let mut v124: *mut u32; // stack - 0x32d8 | x9
  let mut v125: u64; // stack - 0x3060
  let mut v126: u64; // stack - 0x2060
  let mut v127: u64; // stack - 0x1060
  let mut v128: *mut u8; // stack - 0x190 | stack - 0x1c0 | stack - 0x33f0 | x19 | x8
  let mut v129: i64; // stack - 0x1b0 | stack - 0x3400 | x8
  let mut v130: i64; // stack - 0x1a8 | x10 | x21 | x8
  let mut v131: u32; // stack - 0x19c
  let mut v132: *mut i64; // q0 | stack - 0x198 | stack - 0x1c8 | stack - 0x3918 | x20 | x8
  let mut v133: *mut u8; // d0 | stack - 0x190 | x10 | x8
  let mut v134: u64; // q0 | stack - 0x188
  let mut v135: i64; // d0 | stack - 0x180
  let mut v136: i64; // q0 | stack - 0x178
  let mut v137: [u8; 16]; // d0 | q0 | stack - 0x170
  let mut v138: i64; // d0 | stack - 0x160
  let mut v139: i64; // q0 | stack - 0x158
  let mut v140: i64; // d0 | stack - 0x150
  let mut v141: i64; // q0 | stack - 0x148
  let mut v142: i64; // d0 | stack - 0x140
  let mut v143: i64; // q0 | stack - 0x138
  let mut v144: i64; // d0 | stack - 0x130
  let mut v145: i64; // q0 | stack - 0x128
  
  v127 = 0;
  v126 = 0;
  v125 = 0;
  __RNvMs8_NtCsd3o7nXBhynO_6thread16transcript_indexNtB5_14ThreadSnapshot9from_data(v15);
  v34 = __RNvMsF_NtNtCs3D23YHuNlAj_7deltadb6client3mapINtB5_10OrderedMapNtNtB9_13buffer_anchor12BufferAnchoryNtNtCsd3o7nXBhynO_6thread18legacy_suppression13RevertSummaryE5typedB1D_(a1 + 0x370,a2);
  v39 = *((v34 + 0x20) as *mut *mut [u8; 16]);
  if *(*((v34 + 8) as *mut [u8; 16]) as *mut i64) != 0 { // branch-flip
    v40 = a1;
    if v39 != core::ptr::null_mut__ {
      /* kuna: unstructured goto to label_105092444 */ panic!("kuna: unstructured goto to label_105092444");
    }
    v16 = 0;
    v39 = (v34 + 8) as *mut [u8; 16];
  }
  else {
    v16 = 1;
    if v39 == core::ptr::null_mut__ {
      v16 = 2;
    }
  }
  v110 = 0;
  v109 = v34;
  v108 = v39;
  __RNvMsp_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_11BTreeCursorINtNtNtCs3D23YHuNlAj_7deltadb6client3map15OrderedMapEntryNtNtB1a_13buffer_anchor12BufferAnchoryNtNtCsd3o7nXBhynO_6thread18legacy_suppression13RevertSummaryEuNtNtB7_9allocator11RcAllocatorE13seek_to_startB2E_(&mut v16);
  memcpy(&mut v17,&mut v16,0x120);
  v18 &= 0xffffff00;
  v123 = v15;
  v124 = &mut v18;
  __RNvXNtNtCshxvaOLs88l5_5alloc3vec14spec_from_iterINtB4_3VecTjyNtNtCs3D23YHuNlAj_7deltadb13buffer_anchor12BufferAnchorEEINtB2_12SpecFromIterBU_INtNtNtCs8Mbv00yxnRz_4core4iter8adapters12GenericShuntINtNtB2i_3map3MapIB38_INtNtNtB2k_7sources7from_fn6FromFnNCNvMso_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB49_5BTreeINtNtNtB11_6client3map15OrderedMapEntryBX_yNtNtCsd3o7nXBhynO_6thread18legacy_suppression13RevertSummaryENtNtB4b_9allocator11RcAllocatorE4iter0ENCNvMsF_B54_INtB54_10OrderedMapBX_yB5I_E4iter0ENCNvB5K_8classify0EINtNtB2m_6option6OptionNtNtB2m_7convert10InfallibleEEE9from_iterB5M_(&mut v16,&mut v17);
  if v18 as u8 != 0x1 { // branch-flip
    v62 = v109;
    v81 = v108;
    v79 = v16;
    if v16 != -1 {
      v64 = *(__RNvMsr_NtCs3D23YHuNlAj_7deltadb6clientINtB5_8RegisteryE4readCsd3o7nXBhynO_6thread(a1 + 0x350,a2) as *mut u64);
      if (v64 == 0 || (v62 == 0)) {
// label_10509191c:
        *a0 = 0xffffffffffffffff;
        if v79 == 0 {
          __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsd3o7nXBhynO_6thread16transcript_index14ThreadSnapshotEBF_(v15); // return-dupe
          return;
        }
        v40 = v79 * 0x90;
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v81,v40,8); // return-dupe
        __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsd3o7nXBhynO_6thread16transcript_index14ThreadSnapshotEBF_(v15);
        return;
      }
      v66 = &mut v17;
      v67 = v10;
      v84 = v19;
      v68 = v20;
      v88 = &mut v21;
      v86 = &mut v22[4] as *mut u32;
      v87 = v23 as *mut u32;
      v85 = &mut v24;
      v40 = v62 * 0x90;
      v39 = v81;
      loop {
        if v40 == 0 {
          /* kuna: unstructured goto to label_10509191c */ panic!("kuna: unstructured goto to label_10509191c");
        }
        v12 = *v39;
        v39 = &mut v39[9];
        v40 -= 0x90;
        if !(*(&mut v12[8] as *mut u64) != v64) {
          break;
        }
      }
      v22._0_7_ = SUB87((v25 as u64) >> 8,0);
      v17 = SUB81(v25,0);
      v34 = v62 - 1;
      if v34 != 0 {
        if 0x15 <= v62 { // branch-flip
          __RINvNtNtNtCs8Mbv00yxnRz_4core5slice4sort8unstable7ipnsortTjyNtNtCs3D23YHuNlAj_7deltadb13buffer_anchor12BufferAnchorENCINvMB6_SBT_20sort_unstable_by_keyTjyENCNvMs_NtCsd3o7nXBhynO_6thread18legacy_suppressionNtB2A_15ResolvedReverts3new0E0EB2C_(v81,v62,&mut v17);
        }
        else {
          __RINvNtNtNtNtCs8Mbv00yxnRz_4core5slice4sort6shared9smallsort25insertion_sort_shift_leftTjyNtNtCs3D23YHuNlAj_7deltadb13buffer_anchor12BufferAnchorENCINvMB8_SB1m_20sort_unstable_by_keyTjyENCNvMs_NtCsd3o7nXBhynO_6thread18legacy_suppressionNtB34_15ResolvedReverts3new0E0EB36_(v81,v62,1,&mut v17);
        }
      }
      v80 = v62 << 3;
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v35 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v80,8);
      if v35 == 0 {
        __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(8,v80);
        v40 = v80;
        /* kuna: unstructured goto to label_1050924e0 */ panic!("kuna: unstructured goto to label_1050924e0");
      }
      v45 = 0;
      v53 = 0;
      v41 = v34 % 6;
      v40 = 0;
      if v41 != 5 {
        v40 = v41 + 1;
      }
      if 6 <= v62 { // branch-flip
        v53 = 0;
        v45 = 0;
        v36 = (v35 + 0x18) as *mut u64;
        v39 = v81;
        loop {
          v48 = *(&mut (*v39)[8] as *mut u64);
          if *(&mut (*v39)[8] as *mut u64) <= v45 {
            v48 = v45;
          }
          v45 = *(&mut v39[9][8] as *mut u64);
          if *(&mut v39[9][8] as *mut u64) <= v48 {
            v45 = v48;
          }
          v36[-3] = v48;
          v36[-2] = v45;
          v48 = *(&mut v39[0x12][8] as *mut u64);
          if *(&mut v39[0x12][8] as *mut u64) <= v45 {
            v48 = v45;
          }
          v45 = *(&mut v39[0x1b][8] as *mut u64);
          if *(&mut v39[0x1b][8] as *mut u64) <= v48 {
            v45 = v48;
          }
          v36[-1] = v48;
          *v36 = v45;
          v48 = *(&mut v39[0x24][8] as *mut u64);
          if *(&mut v39[0x24][8] as *mut u64) <= v45 {
            v48 = v45;
          }
          v45 = *(&mut v39[0x2d][8] as *mut u64);
          if *(&mut v39[0x2d][8] as *mut u64) <= v48 {
            v45 = v48;
          }
          v36[1] = v48;
          v36[2] = v45;
          v39 = &mut v39[0x36];
          v53 -= 6;
          v36 = &mut v36[6];
          if !(v40 - v62 != v53) {
            break;
          }
        }
        if v41 != 5 {
          v53 = -v53;
          /* kuna: unstructured goto to label_105091684 */ panic!("kuna: unstructured goto to label_105091684");
        }
      }
      else {
// label_105091684:
        v36 = (v35 + v53 * 8) as *mut u64;
        v54 = &mut v81[v53 * 9][8] as *mut u64;
        loop {
          v55 = &mut v54[0x12];
          v41 = *v54;
          if *v54 <= v45 {
            v41 = v45;
          }
          v54 = &mut v36[1];
          *v36 = v41;
          v40 -= 1;
          v45 = v41;
          v36 = v54;
          v54 = v55;
          if !(v40 != 0) {
            break;
          }
        }
      }
      v40 = v62 << 4;
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v39 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v40,8) as *mut [u8; 16];
      if v39 == core::ptr::null_mut__ {
// label_1050924e0:
        __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(8,v40);
        v62 = v43;
        /* kuna: unstructured goto to label_1050924ec */ panic!("kuna: unstructured goto to label_1050924ec");
      }
      v45 = 0;
      if v34 != 0 {
        v51 = &mut v39[1];
        v56 = v81;
        loop {
          v51[-1] = NEON_ext(*v56,*v56,8,1);
          v52 = &mut v51[2];
          *v51 = NEON_ext(v56[9],v56[9],8,1);
          v45 += 2;
          v56 = &mut v56[0x12];
          v51 = v52;
          if !(v62 & 0xfffffffffffffffe != v45) {
            break;
          }
        }
        if v62 & 1 == 0 {
          /* kuna: unstructured goto to label_105091718 */ panic!("kuna: unstructured goto to label_105091718");
        }
      }
      v39[v45] = NEON_ext(v81[v45 * 9],v81[v45 * 9],8,1);
// label_105091718:
      v82 = v35;
      v83 = v39;
      v56 = v81;
      if v62 != 1 {
        /* kuna: unstructured goto to label_10509245c */ panic!("kuna: unstructured goto to label_10509245c");
      }
      loop {
        v34 = 0xffffffffffffffff;
        v53 = v40;
        loop {
          v45 = *(&mut v39[-1][v53 + 8] as *mut u64);
          if v34 <= *(&mut v39[-1][v53 + 8] as *mut u64) {
            v45 = v34;
          }
          *(&mut v39[-1][v53 + 8] as *mut u64) = v45;
          v53 -= 0x10;
          v34 = v45;
          if !(v53 != 0) {
            break;
          }
        }
        v93 = v56[1][0];
        v11._0_16_ = *(&mut v56[5][1] as *mut [u8; 16]);
        v7._0_16_ = *(&mut v56[6][1] as *mut [u8; 16]);
        v115 = *(*(&mut v56[5][1] as *mut [u8; 16]) as *mut u64);
        v116 = *(&mut v56[5][9] as *mut u64);
        v117 = *(*(&mut v56[6][1] as *mut [u8; 16]) as *mut u64);
        v118 = *(&mut v56[6][9] as *mut u64);
        v8._0_16_ = *(&mut v56[7][1] as *mut [u8; 16]);
        v119 = *(*(&mut v56[7][1] as *mut [u8; 16]) as *mut u64);
        v120 = *(&mut v56[7][9] as *mut u64);
        v73 = *(&mut v56[8][8] as *mut u64);
        *(&mut v66[0x6f] as *mut u64) = *(v56[8] as *mut u64);
        *(&mut v66[0x77] as *mut u64) = v73;
        v73 = *(&mut v56[1][1] as *mut u64);
        v74 = *(&mut v56[1][9] as *mut u64);
        v76 = *(&mut v56[2][1] as *mut u64);
        v34 = *(&mut v56[2][9] as *mut u64);
        v22._0_7_ = SUB87((v73 as u64) >> 8,0);
        v17 = v73 as u8;
        v22._7_8_ = v74;
        v113 = ((v76 as u64) >> 0x28) as [u8; 3];
        v24 = ((v76 as u64) >> 8) as u32;
        v23[3] = v76 as u8;
        v27 = v34;
        v69 = *(*(&mut v56[3][1] as *mut [u8; 16]) as *mut u64);
        v75 = *(&mut v56[3][9] as *mut u64);
        v77 = *(&mut v56[4][9] as *mut u64);
        v31._0_16_ = *(&mut v56[3][1] as *mut [u8; 16]);
        v114._0_16_ = *(&mut v56[4][1] as *mut [u8; 16]);
        v10._0_16_ = ZEXT816(8) << 0x40;
        v26 = 0;
        v90 = core::ptr::null_mut__;
        v91 = 8;
        v92 = 0;
        *(&mut v67[0x61] as *mut u64) = *(*(&mut v56[4][1] as *mut [u8; 16]) as *mut u64);
        *(&mut v67[0x69] as *mut u64) = v77;
        *(&mut v67[0x51] as *mut u64) = v69;
        *(&mut v67[0x59] as *mut u64) = v75;
        *(&mut v67[0x41] as *mut u64) = v76;
        *(&mut v67[0x49] as *mut u64) = v34;
        *(&mut v67[0x31] as *mut u64) = v73;
        *(&mut v67[0x39] as *mut u64) = v74;
        v78 = *(&mut v66[0x6f] as *mut [u8; 16]);
        *(&mut v67[0x91] as *mut [u8; 16]) = v8._0_16_;
        *(&mut v67[0x81] as *mut [u8; 16]) = v7._0_16_;
        *(&mut v67[0x71] as *mut [u8; 16]) = v11._0_16_;
        v107._0_16_ = v78;
        __RNvNtCsd3o7nXBhynO_6thread10generation24current_generation_state(&mut v16,a1,a2);
        if v16 as u8 != 0x1 { // branch-flip
          if v16 as u8 == 0x2 {
            v68 = v84;
            /* kuna: unstructured goto to label_105091810 */ panic!("kuna: unstructured goto to label_105091810");
          }
        }
        else {
// label_105091810:
          v36 = __RNvMsF_NtNtCs3D23YHuNlAj_7deltadb6client3mapINtB5_10OrderedMapNtNtB9_13buffer_anchor12BufferAnchoryE3getCsd3o7nXBhynO_6thread(a1 + 0x390,v68,a2) as *mut u64;
          if (v36 != core::ptr::null_mut__ && (*v36 < v64)) {
            v11._0_16_ = __RNvMsB_NtCs3D23YHuNlAj_7deltadb6clientNtB5_14BufferSnapshot14resolve_anchor(v15,v68);
            v34 = SUB168(v11._0_16_,8);
            if SUB168(v11._0_16_,0) == 1 {
              v45 = v92;
              v115 = v68[8];
              v116 = v68[9];
              v117 = v68[10];
              v118 = v68[0xb];
              v119 = v68[0xc];
              v120 = v68[0xd];
              v121 = v68[0xe];
              v122 = v68[0xf];
              v73 = v68[2];
              v22._0_7_ = SUB87((*v68 as u64) >> 8,0);
              v17 = *v68 as u8;
              v22._7_8_ = v68[1];
              v113 = ((v73 as u64) >> 0x28) as [u8; 3];
              v24 = ((v73 as u64) >> 8) as u32;
              v23[3] = v73 as u8;
              v27 = v68[3];
              v31._0_16_ = *(&mut v68[4] as *mut [u8; 16]);
              v114._0_16_ = *(&mut v68[6] as *mut [u8; 16]);
              if v92 == v26 {
                __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecNtCsd3o7nXBhynO_6thread17UserMessageAnchorE8grow_oneBO_(&mut v26);
              }
              v2 = (v91 + v45 * 0x80) as *mut u64;
              v2[8] = v115;
              v2[9] = v116;
              v2[10] = v117;
              v2[0xb] = v118;
              v2[0xc] = v119;
              v2[0xd] = v120;
              v2[0xe] = v121;
              v2[0xf] = v122;
              *v2 = CONCAT71(v22._0_7_,v17);
              v2[1] = v22._7_8_;
              v2[2] = CONCAT35(v113,CONCAT41(v24,v23[3]));
              v2[3] = v27;
              v2[4] = v31._0_8_;
              v2[5] = v31._8_8_;
              *(&mut v2[6] as *mut [u8; 16]) = v114._0_16_;
              v92 = v45 + 1;
              __RNvMs8_NtCsd3o7nXBhynO_6thread16transcript_indexNtB5_14ThreadSnapshot47source_segments_with_offsets_starting_at_offset(&mut v17,v15,v34);
              v11._0_16_ = __RINvYINtNtNtNtCs8Mbv00yxnRz_4core4iter7sources7from_fn6FromFnNCNvMs8_NtCsd3o7nXBhynO_6thread16transcript_indexNtB15_14ThreadSnapshot47source_segments_with_offsets_starting_at_offset0ENtNtNtBa_6traits8iterator8Iterator8try_folduNCINvNvB2V_8find_map5checkTjRINtNtNtCs3D23YHuNlAj_7deltadb6client3map15OrderedMapEntryNtNtB4d_13buffer_anchor12BufferAnchorNtNtB17_15message_segment14MessageSegmentNtB15_17TranscriptSummaryEEjNCNvNtB17_18legacy_suppression8classifys2_0E0INtNtNtBc_3ops12control_flow11ControlFlowjEEB17_(&mut v17,v34);
              v68 = SUB168(v11._0_16_,8);
              if SUB168(v11._0_16_,0) != 1 {
                v68 = __RNvMsB_NtCs3D23YHuNlAj_7deltadb6clientNtB5_14BufferSnapshot3len(v15) as *mut u64;
              }
              __RNvXNtCsaXgZSdqfaJg_8arrayvec8arrayvecINtB2_8ArrayVecINtNtCs2EvyNBZUBuT_17delta_collections5btree11CursorFrameINtNtNtCs3D23YHuNlAj_7deltadb6client3map15OrderedMapEntryNtNtB1R_13buffer_anchor12BufferAnchorNtNtCsd3o7nXBhynO_6thread15message_segment14MessageSegmentNtNtB3k_16transcript_index17TranscriptSummaryENtB4e_10SeekPrefixNtNtBU_9allocator11RcAllocatorEKj10_ENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropB3k_(&mut v27);
              v12 = v90;
              if v90 == v10._0_8_ as *mut u8 {
                __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtNtCs8Mbv00yxnRz_4core3ops5range5RangejEE8grow_oneCs4Xl2xw3ZkfK_11zeta_prompt(v10);
              }
              v36 = (v10._8_8_ + v12 as i64 * 0x10) as *mut u64;
              *v36 = v34;
              v36[1] = v68 as u64;
              v90 = &mut v12[1];
              v64 = v34;
            }
          }
        }
        v9._0_16_ = ZEXT816(8) << 0x40;
        v128 = core::ptr::null_mut__;
        v30 = 0;
        v129 = 8;
        v130 = 0;
        if v28[0] == 0 {
          v18 = 1;
          if v89 == core::ptr::null_mut__ {
            v18 = 2;
          }
          /* kuna: unstructured goto to label_1050919c8 */ panic!("kuna: unstructured goto to label_1050919c8");
        }
        if v89 == core::ptr::null_mut__ {
          /* kuna: unstructured goto to label_1050919ac */ panic!("kuna: unstructured goto to label_1050919ac");
        }
// label_105092444:
        __RNvNtCs8Mbv00yxnRz_4core9panicking9panic_fmt(0x1090e660f,0x5b,0x1098a5d68);
// label_10509245c:
        if 0x15 <= v62 { // branch-flip
// label_1050924ec:
          __RINvNtNtNtCs8Mbv00yxnRz_4core5slice4sort8unstable7ipnsortTyjENvYBT_NtNtB8_3cmp10PartialOrd2ltECsd3o7nXBhynO_6thread(v83,v62,v25);
          v39 = v83;
        }
        else {
          __RINvNtNtNtNtCs8Mbv00yxnRz_4core5slice4sort6shared9smallsort25insertion_sort_shift_leftTyjENvYB1m_NtNtBa_3cmp10PartialOrd2ltECsd3o7nXBhynO_6thread(v83,v62,1,v25);
          v39 = v83;
        }
        v35 = v82;
        v56 = v81;
      }
    }
  }
  else if v16 != 0 {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v108,v16 * 0x90,8);
  }
  *a0 = 0xffffffffffffffff;
  __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsd3o7nXBhynO_6thread16transcript_index14ThreadSnapshotEBF_(v15);
  return;
// label_1050919ac:
  v18 = 0;
  v89 = v28;
// label_1050919c8:
  v134 &= 0xffffffff00000000;
  v133 = v29;
  v131 = 0;
  v132 = v89;
  __RNvMsp_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_11BTreeCursorINtNtNtCs3D23YHuNlAj_7deltadb6client3map15OrderedMapEntryNtNtB1a_13buffer_anchor12BufferAnchorNtNtCsd3o7nXBhynO_6thread15message_segment14MessageSegmentNtNtB2D_16transcript_index17TranscriptSummaryEuNtNtB7_9allocator11RcAllocatorE13seek_to_startB2D_(&mut v18);
  memcpy(&mut v17,&mut v18,0x120);
  v45 = 0;
  v34 = 0;
  v123 = v15;
// label_105091a14:
  v13 = 1;
  v48 = v34;
  v41 = v45;
// label_105091a24:
  if v27 as i32 != 0 {
    v53 = (v27 & 0xffffffff) * 0x10;
    v42 = *(&mut v23[v53 + 3] as *mut *mut i64);
    if (*v42 != 1 || (v46 = *(&mut v31[v53 + -8] as *mut u64), *(&mut v42[2] as *mut u32) <= v46)) {
      /* kuna: unstructured goto to label_105091eb4 */ panic!("kuna: unstructured goto to label_105091eb4");
    }
    __RNvMsp_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_11BTreeCursorINtNtNtCs3D23YHuNlAj_7deltadb6client3map15OrderedMapEntryNtNtB1a_13buffer_anchor12BufferAnchorNtNtCsd3o7nXBhynO_6thread15message_segment14MessageSegmentNtNtB2D_16transcript_index17TranscriptSummaryEuNtNtB7_9allocator11RcAllocatorE4nextB2D_(&mut v17);
    v1 = &mut v42[v46 * 0xfe + 0xea];
    v33 = __RNvMsB_NtCs3D23YHuNlAj_7deltadb6clientNtB5_14BufferSnapshot17anchor_is_visible(v123,&mut v42[v46 * 0xfe + 0xea]);
    if v33 == 0 {
      /* kuna: unstructured goto to label_105091a24 */ panic!("kuna: unstructured goto to label_105091a24");
    }
    v11._0_16_ = __RNvMsB_NtCs3D23YHuNlAj_7deltadb6clientNtB5_14BufferSnapshot14resolve_anchor(v15,&mut v42[v46 * 0xfe + 0xea]);
    v45 = SUB168(v11._0_16_,8);
    if SUB168(v11._0_16_,0) & 1 == 0 {
      /* kuna: unstructured goto to label_105091a24 */ panic!("kuna: unstructured goto to label_105091a24");
    }
    v34 = v42[v46 * 0xfe + 4];
    v53 = 0xf;
    if 0xf <= v34 {
      v53 = v34 - 0xf;
    }
    if v53 != 2 { // branch-flip
      if v53 != 3 { // branch-flip
        if (v53 == 6 && (v36 = __RNvMsF_NtNtCs3D23YHuNlAj_7deltadb6client3mapINtB5_10OrderedMapNtNtB9_13buffer_anchor12BufferAnchoryE3getCsd3o7nXBhynO_6thread(a1 + 0x390,v1,a2) as *mut u64, v36 != core::ptr::null_mut__)) {
          if v62 != 1 { // branch-flip
            v53 = 0;
            v34 = v62;
            loop {
              v65 = (v34 >> 1) + v53;
              if *(v56[v65 * 9] as *mut u64) <= v45 {
                v53 = v65;
              }
              v34 -= v34 >> 1;
              if !(1 < v34) {
                break;
              }
            }
          }
          else {
            v53 = 0;
          }
          if *(v56[v53 * 9] as *mut u64) <= v45 {
            v53 += 1;
          }
          if v53 != 0 {
            v34 = v53 - 1;
            if v62 <= v34 {
              v37 = __RNvNtCs8Mbv00yxnRz_4core9panicking18panic_bounds_check(v34,v62,0x1098a9a28);
              __RNvNtCs8Mbv00yxnRz_4core9panicking18panic_bounds_check(v37,v62,0x1098a9a28); // return-dupe, warn: funcboundflow: fall-through reached the next function entry; truncating flow here
            }
            if *v36 < *((v35 + v34 * 8) as *mut u64) {
              v11._0_16_ = __RNvMsB_NtCs3D23YHuNlAj_7deltadb6clientNtB5_14BufferSnapshot14resolve_anchor(v15,&mut v42[v46 * 0xfe + 0x1e]);
              if SUB168(v11._0_16_,0) == 1 {
                v12 = v90;
                if v90 == v10._0_8_ as *mut u8 {
                  __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtNtCs8Mbv00yxnRz_4core3ops5range5RangejEE8grow_oneCs4Xl2xw3ZkfK_11zeta_prompt(v10);
                }
                v36 = (v10._8_8_ + v12 as i64 * 0x10) as *mut u64;
                *v36 = v45;
                v36[1] = SUB168(v11._0_16_,8);
                v90 = &mut v12[1];
              }
            }
          }
        }
      }
      else {
        __RNvMsB_NtCs3D23YHuNlAj_7deltadb6clientNtB5_14BufferSnapshot20resolve_anchor_range(&mut v18,v15,&mut v42[v46 * 0xfe + 0x19]);
        if v18 & 1 != 0 {
          v53 = v130;
          v11._8_8_ = v133 as u64;
          v11._0_8_ = v132 as u64;
          if v130 == v30 {
            __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtNtCs8Mbv00yxnRz_4core3ops5range5RangejEE8grow_oneCs4Xl2xw3ZkfK_11zeta_prompt(&mut v30);
          }
          *((v129 + v53 * 0x10) as *mut [u8; 16]) = v11._0_16_;
          v130 = v53 + 1; // crossjump-dupe
        }
      }
    }
    else {
      v11._0_16_ = __RNvMsB_NtCs3D23YHuNlAj_7deltadb6clientNtB5_14BufferSnapshot14resolve_anchor(v15,&mut v42[v46 * 0xfe + 0x25]);
      if SUB168(v11._0_16_,0) & 1 != 0 {
        v53 = v130;
        if v130 == v30 {
          __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtNtCs8Mbv00yxnRz_4core3ops5range5RangejEE8grow_oneCs4Xl2xw3ZkfK_11zeta_prompt(&mut v30);
          v35 = v82;
        }
        v36 = (v129 + v53 * 0x10) as *mut u64;
        *v36 = v45;
        v36[1] = SUB168(v11._0_16_,8);
        v130 = v53 + 1;
      }
    }
    v12 = v128;
    v34 = v42[v46 * 0xfe + 4];
    v37 = 0xf;
    if 0xf <= v34 {
      v37 = v34 - 0xf;
    }
    if 0xd < v37 {
      /* kuna: unstructured goto to label_105091a24 */ panic!("kuna: unstructured goto to label_105091a24");
    }
    if 0x2c03 >> ((v37 as u32 & 0x1f) as u64) & 1 == 0 {
      /* kuna: unstructured goto to label_105091a24 */ panic!("kuna: unstructured goto to label_105091a24");
    }
    if v13 {
      v34 = 0;
      if v62 != 0 {
        if v62 != 1 { // branch-flip
          v34 = 0;
          v47 = v62;
          loop {
            v3 = (v47 >> 1) + v34;
            if *(v83[v3] as *mut u64) <= v48 {
              v34 = v3;
            }
            v47 -= v47 >> 1;
            if !(1 < v47) {
              break;
            }
          }
        }
        else {
          v34 = 0;
        }
        if *(v83[v34] as *mut u64) <= v48 {
          v34 += 1;
        }
      }
      if (v34 < v62 && (v34 = *(&mut v83[v34][8] as *mut u64), v34 < v45)) {
        if v41 <= v34 {
          v41 = v34;
        }
        if v128 == v9._0_8_ as *mut u8 {
          __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtNtCs8Mbv00yxnRz_4core3ops5range5RangejEE8grow_oneCs4Xl2xw3ZkfK_11zeta_prompt(v9);
        }
        v36 = (v9._8_8_ + v12 as i64 * 0x10) as *mut u64;
        *v36 = v41;
        v36[1] = v45;
        v128 = &mut v12[1];
      }
    }
    v36 = __RNvMsF_NtNtCs3D23YHuNlAj_7deltadb6client3mapINtB5_10OrderedMapNtNtB9_13buffer_anchor12BufferAnchoryE3getCsd3o7nXBhynO_6thread(a1 + 0x390,v1,a2) as *mut u64;
    v41 = v45;
    if v36 == core::ptr::null_mut__ {
      v13 = 0;
      v34 = v60;
// label_105091d74:
      v32 = 0x2c01 >> ((v37 as u32 & 0x1f) as u64) & 1 != 0;
      if v32 {
        v13 = 1;
      }
      v48 = 0;
      if !v32 {
        v48 = v34;
      }
      /* kuna: unstructured goto to label_105091a24 */ panic!("kuna: unstructured goto to label_105091a24");
    }
    v47 = v92;
    v34 = *v36;
    if v37 != 1 {
      v13 = 1;
      /* kuna: unstructured goto to label_105091d74 */ panic!("kuna: unstructured goto to label_105091d74");
    }
    if v62 != 1 { // branch-flip
      v53 = 0;
      v48 = v62;
      loop {
        v65 = (v48 >> 1) + v53;
        if *(v56[v65 * 9] as *mut u64) <= v45 {
          v53 = v65;
        }
        v48 -= v48 >> 1;
        if !(1 < v48) {
          break;
        }
      }
    }
    else {
      v53 = 0;
    }
    if *(v56[v53 * 9] as *mut u64) <= v45 {
      v53 += 1;
    }
    v13 = 1;
    v48 = v34;
    if v53 == 0 {
      /* kuna: unstructured goto to label_105091a24 */ panic!("kuna: unstructured goto to label_105091a24");
    }
    v37 = v53 - 1;
    if v62 <= v37 {
      __RNvNtCs8Mbv00yxnRz_4core9panicking18panic_bounds_check(v37,v62,0x1098a9a28);
    }
    v13 = 1;
    if *((v35 + v37 * 8) as *mut u64) <= v34 {
      /* kuna: unstructured goto to label_105091a24 */ panic!("kuna: unstructured goto to label_105091a24");
    }
    v138 = v42[v46 * 0xfe + 0xf2];
    v139 = v42[v46 * 0xfe + 0xf3];
    v140 = v42[v46 * 0xfe + 0xf4];
    v141 = v42[v46 * 0xfe + 0xf5];
    v142 = v42[v46 * 0xfe + 0xf6];
    v143 = v42[v46 * 0xfe + 0xf7];
    v144 = v42[v46 * 0xfe + 0xf8];
    v145 = v42[v46 * 0xfe + 0xf9];
    v132 = v42[v46 * 0xfe + 0xeb] as *mut i64;
    v131 = ((*v1 as u64) >> 0x20) as u32;
    v18 = *v1 as u32;
    v133 = v42[v46 * 0xfe + 0xec] as *mut u8;
    v134 = v42[v46 * 0xfe + 0xed];
    v135 = v42[v46 * 0xfe + 0xee];
    v136 = v42[v46 * 0xfe + 0xef];
    v137._0_16_ = *(&mut v42[v46 * 0xfe + 0xf0] as *mut [u8; 16]);
    if v92 == v26 {
      __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecNtCsd3o7nXBhynO_6thread17UserMessageAnchorE8grow_oneBO_(&mut v26);
    }
    v2 = (v91 + v47 * 0x80) as *mut u64;
    v2[8] = v138;
    v2[9] = v139;
    v2[10] = v140;
    v2[0xb] = v141;
    v2[0xc] = v142;
    v2[0xd] = v143;
    v2[0xe] = v144;
    v2[0xf] = v145;
    *v2 = CONCAT44(v131,v18);
    v2[1] = v132 as u64;
    v2[2] = v133 as u64;
    v2[3] = v134;
    v2[4] = v135;
    v2[5] = v136;
    v2[6] = v137._0_8_;
    v2[7] = v137._8_8_;
    v92 = v47 + 1;
    /* kuna: unstructured goto to label_105091a14 */ panic!("kuna: unstructured goto to label_105091a14");
  }
// label_105091eb4:
  v34 = __RNvMsB_NtCs3D23YHuNlAj_7deltadb6clientNtB5_14BufferSnapshot3len(v15);
  if v13 {
    v12 = v128;
    if v62 != 0 { // branch-flip
      if v62 != 1 { // branch-flip
        v45 = 0;
        v46 = v62;
        loop {
          v37 = (v46 >> 1) + v45;
          if *(v83[v37] as *mut u64) <= v48 {
            v45 = v37;
          }
          v46 -= v46 >> 1;
          if !(1 < v46) {
            break;
          }
        }
      }
      else {
        v45 = 0;
      }
      if *(v83[v45] as *mut u64) <= v48 {
        v45 += 1;
      }
    }
    else {
      v45 = 0;
    }
    if (v45 < v62 && (v45 = *(&mut v83[v45][8] as *mut u64), v45 < v34)) {
      if v41 <= v45 {
        v41 = v45;
      }
      if v128 == v9._0_8_ as *mut u8 {
        __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtNtCs8Mbv00yxnRz_4core3ops5range5RangejEE8grow_oneCs4Xl2xw3ZkfK_11zeta_prompt(v9);
      }
      v36 = (v9._8_8_ + v12 as i64 * 0x10) as *mut u64;
      *v36 = v41;
      v36[1] = v34;
      v128 = &mut v12[1];
    }
  }
  v22._7_8_ = SUB168(v9._0_16_,8);
  v22._0_7_ = SUB167(v9._0_16_,1);
  v17 = SUB161(v9._0_16_,0);
  v113 = ((v128 as u64) >> 0x28) as [u8; 3];
  v24 = ((v128 as u64) >> 8) as u32;
  v23[3] = SUB81(v128,0);
  __RNvNtCsd3o7nXBhynO_6thread18legacy_suppression12merge_ranges(&mut v18,&mut v17);
  v128 = v133;
  v9._4_4_ = v131;
  v9._0_4_ = v18;
  v9._8_8_ = v132 as u64;
  if v133 == core::ptr::null_mut__ {
    /* kuna: unstructured goto to label_1050922bc */ panic!("kuna: unstructured goto to label_1050922bc");
  }
  v1 = &mut v132[v133 as i64 * 2];
  v42 = v132;
// label_105091ff4:
  v35 = *v42;
  __RNvMsB_NtCs3D23YHuNlAj_7deltadb6clientNtB5_14BufferSnapshot33visible_attribution_runs_in_range(&mut v17,v15,v35,v42[1]);
  v14 = v22._7_8_;
  v53 = CONCAT71(v22._0_7_,v17);
  v65 = CONCAT35(v113,CONCAT41(v24,v23[3]));
  if v65 == 0 {
    /* kuna: unstructured goto to label_10509229c */ panic!("kuna: unstructured goto to label_10509229c");
  }
  v63 = v22._7_8_ + v65 * 0x28;
  v65 = v22._7_8_;
// label_10509204c:
  v5 = *((v65 + 8) as *mut u8);
  if v5 == 0xff {
    /* kuna: unstructured goto to label_10509229c */ panic!("kuna: unstructured goto to label_10509229c");
  }
  v4 = *((v65 + 0x20) as *mut i64) + v35;
  if v5 != 2 {
    v11._0_16_ = *((v65 + 9) as *mut [u8; 16]);
    v23[3] = SUB161(v11._0_16_,0xf);
    v22._7_8_ = SUB168(v11._0_16_,7);
    v22._0_7_ = SUB167(v11._0_16_,0);
    v24 = *((v65 + 0x19) as *mut u32);
    v38 = __RNvMse_NtNtCs3D23YHuNlAj_7deltadb6client3mapINtB5_7MapCoreNtNtB9_5delta7ActorIdNtNtCsd3o7nXBhynO_6thread15message_segment18AgentActorMetadataINtB5_9HashStoreBU_B1f_EE7adapterB1j_(a1 + 0x170,a2);
    v12 = v90;
    if v5 & 1 != 0 { // branch-flip
      v50 = *(&mut v66[1] as *mut u32) ^ 0xa0f02e8b;
      v57 = v87;
      v59 = v88;
      v61 = v86;
    }
    else {
      v50 = *(&mut v66[1] as *mut u32) ^ 0x229b22a6;
      v50 = *(&mut v66[5] as *mut u32) ^ (v50 * 0x27220a95 >> 0x1b | v50 * -0x1bbead60);
      v57 = v85;
      v59 = v87;
      v61 = v88;
    }
    v44 = 0;
    v38 = *((v38 + 0x20) as *mut i64);
    v50 = *v61 ^ (v50 * 0x27220a95 >> 0x1b | v50 * -0x1bbead60);
    v50 = *v59 ^ (v50 * 0x27220a95 >> 0x1b | v50 * -0x1bbead60);
    v58 = *((v38 + 0x10) as *mut i64);
    while v58 == 0 {
      v6 = 1 << (((*v57 ^ (v50 * 0x27220a95 >> 0x1b | v50 * -0x1bbead60)) * 0x27220a95 >> ((v44 & 0x1f) as u64) & 0x1f) as u64);
      if *((v38 + 0x120) as *mut u32) & v6 == 0 {
        /* kuna: unstructured goto to label_105092040 */ panic!("kuna: unstructured goto to label_105092040");
      }
      v6 = *((v38 + 0x120) as *mut u32) & v6 - 1;
      v70 = POPCOUNT((v6 >> 8) as u8);
      v71 = POPCOUNT((v6 >> 0x10) as u8);
      v72 = POPCOUNT((v6 >> 0x18) as u8);
      v38 = *((v38 + CONCAT41(CONCAT13(v72,CONCAT12(v71,CONCAT11(v70,POPCOUNT(v6 as u8)))) >> 8,POPCOUNT(v6 as u8) + v70 + v71 + v72) as u64 * 8 + 0x20) as *mut i64);
      v44 += 5;
      v58 = *((v38 + 0x10) as *mut i64);
    }
    if v58 != 1 { // branch-flip
      if *((v38 + 0x28) as *mut i64) != 0 {
        v58 = *((v38 + 0x28) as *mut i64) * 0xa0;
        if v5 & 1 != 0 { // branch-flip
          v49 = (*((v38 + 0x20) as *mut i64) + 0x85) as *mut i64;
          loop {
            if (*((v49 as i64 + -1) as *mut u8) != b'\0' && (v49[1] == *(&mut v66[9] as *mut i64) && *v49 == *(&mut v66[1] as *mut i64))) {
              /* kuna: unstructured goto to label_105092280 */ panic!("kuna: unstructured goto to label_105092280");
            }
            v49 = &mut v49[0x14];
            v58 -= 0xa0;
            if !(v58 != 0) {
              break;
            }
          }
        }
        else {
          v49 = (*((v38 + 0x20) as *mut i64) + 0x85) as *mut i64;
          loop {
            if (*((v49 as i64 + -1) as *mut u8) & 1 == 0 && ((*v49 == *(&mut v66[1] as *mut i64) && v49[1] == *(&mut v66[9] as *mut i64)) && *(&mut v49[2] as *mut i32) == *(&mut v66[0x11] as *mut i32))) {
              /* kuna: unstructured goto to label_105092280 */ panic!("kuna: unstructured goto to label_105092280");
            }
            v49 = &mut v49[0x14];
            v58 -= 0xa0;
            if !(v58 != 0) {
              break;
            }
          }
        }
      }
    }
    else {
      v34 = *((v38 + 0x298) as *mut u64);
      if 5 <= v34 { // branch-flip
        v58 = *((v38 + 0x18) as *mut i64);
        v34 = *((v38 + 0x20) as *mut u64);
      }
      else {
        v58 = v38 + 0x18;
      }
      if v34 != 0 {
        v38 = v34 * 0xa0;
        if v5 & 1 != 0 { // branch-flip
          v49 = (v58 + 0x85) as *mut i64;
          loop {
            if (*((v49 as i64 + -1) as *mut u8) != b'\0' && (v49[1] == *(&mut v66[9] as *mut i64) && *v49 == *(&mut v66[1] as *mut i64))) {
              /* kuna: unstructured goto to label_105092280 */ panic!("kuna: unstructured goto to label_105092280");
            }
            v49 = &mut v49[0x14];
            v38 -= 0xa0;
            if !(v38 != 0) {
              break;
            }
          }
        }
        else {
          v49 = (v58 + 0x85) as *mut i64;
          loop {
            if (*((v49 as i64 + -1) as *mut u8) & 1 == 0 && ((*v49 == *(&mut v66[1] as *mut i64) && v49[1] == *(&mut v66[9] as *mut i64)) && *(&mut v49[2] as *mut i32) == *(&mut v66[0x11] as *mut i32))) {
              /* kuna: unstructured goto to label_105092280 */ panic!("kuna: unstructured goto to label_105092280");
            }
            v49 = &mut v49[0x14];
            v38 -= 0xa0;
            if !(v38 != 0) {
              break;
            }
          }
        }
      }
    }
  }
  /* kuna: unstructured goto to label_105092040 */ panic!("kuna: unstructured goto to label_105092040");
// label_105092280:
  if v90 == v10._0_8_ as *mut u8 {
    __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtNtCs8Mbv00yxnRz_4core3ops5range5RangejEE8grow_oneCs4Xl2xw3ZkfK_11zeta_prompt(v10);
  }
  v49 = (v10._8_8_ + v12 as i64 * 0x10) as *mut i64;
  *v49 = v35;
  v49[1] = v4;
  v90 = &mut v12[1];
// label_105092040:
  v65 += 0x28;
  v35 = v4;
  if v65 == v63 {
    /* kuna: unstructured goto to label_10509229c */ panic!("kuna: unstructured goto to label_10509229c");
  }
  /* kuna: unstructured goto to label_10509204c */ panic!("kuna: unstructured goto to label_10509204c");
// label_10509229c:
  if v53 != 0 {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v14,v53 * 0x28,8);
  }
  v42 = &mut v42[2];
  if v42 == v1 {
    /* kuna: unstructured goto to label_1050922bc */ panic!("kuna: unstructured goto to label_1050922bc");
  }
  /* kuna: unstructured goto to label_105091ff4 */ panic!("kuna: unstructured goto to label_105091ff4");
// label_1050922bc:
  v27 = v129 + v130 * 0x10;
  v22._0_7_ = SUB87((v129 as u64) >> 8,0);
  v17 = v129 as u8;
  v22._7_8_ = v129;
  v113 = ((v30 as u64) >> 0x28) as [u8; 3];
  v24 = ((v30 as u64) >> 8) as u32;
  v23[3] = v30 as u8;
  v31._0_8_ = v9 as u64;
  __RINvMsj_NtCshxvaOLs88l5_5alloc3vecINtB6_3VecINtNtNtCs8Mbv00yxnRz_4core3ops5range5RangejEE16extend_desugaredINtNtNtNtBN_4iter8adapters6filter6FilterINtNtB6_9into_iter8IntoIterBG_ENCNvNtCsd3o7nXBhynO_6thread18legacy_suppression8classifys7_0EEB2W_(v10,&mut v17);
  v22._7_8_ = SUB168(v10._0_16_,8);
  v22._0_7_ = SUB167(v10._0_16_,1);
  v17 = SUB161(v10._0_16_,0);
  v113 = ((v90 as u64) >> 0x28) as [u8; 3];
  v24 = ((v90 as u64) >> 8) as u32;
  v23[3] = SUB81(v90,0);
  __RNvNtCsd3o7nXBhynO_6thread18legacy_suppression12merge_ranges(&mut v18,&mut v17);
  v10._4_4_ = v131;
  v10._0_4_ = v18;
  v10._8_8_ = v132 as u64;
  v90 = v133;
  v12 = v15;
  v131 = ((v12 as u64) >> 0x20) as u32;
  v18 = v12 as u32;
  v22._0_7_ = SUB87((&mut v18 as u64) >> 8,0);
  v17 = SUB81(&mut v18,0);
  if 2 <= v92 {
    if 0x15 <= v92 { // branch-flip
      __RINvNtNtNtCs8Mbv00yxnRz_4core5slice4sort6stable14driftsort_mainNtNtCs3D23YHuNlAj_7deltadb13buffer_anchor12BufferAnchorNCINvMNtCshxvaOLs88l5_5alloc5sliceSBZ_7sort_byNCNvNtCsd3o7nXBhynO_6thread18legacy_suppression8classifys8_0E0INtNtB20_3vec3VecBZ_EEB2I_(v91,v92,&mut v17);
      v12 = CONCAT44(v131,v18) as *mut u8;
    }
    else {
      __RINvNtNtNtNtCs8Mbv00yxnRz_4core5slice4sort6shared9smallsort25insertion_sort_shift_leftNtNtCs3D23YHuNlAj_7deltadb13buffer_anchor12BufferAnchorNCINvMNtCshxvaOLs88l5_5alloc5sliceSB1m_7sort_byNCNvNtCsd3o7nXBhynO_6thread18legacy_suppression8classifys8_0E0EB36_(v91,v92,1,&mut v17);
      v12 = CONCAT44(v131,v18) as *mut u8;
    }
  }
  v131 = ((v12 as u64) >> 0x20) as u32;
  v18 = v12 as u32;
  __RINvMs_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtNtCs3D23YHuNlAj_7deltadb13buffer_anchor12BufferAnchorE8dedup_byNCNvMs4_B5_Bv_5dedup0ECsd3o7nXBhynO_6thread(&mut v26);
  a0[0x10] = v103;
  a0[0x11] = v104;
  a0[0x12] = v105;
  a0[0x13] = v106;
  a0[0x14] = v107._0_8_;
  a0[0x15] = v107._8_8_;
  a0[8] = v95;
  a0[9] = v96;
  a0[10] = v97;
  a0[0xb] = v98;
  a0[0xc] = v99;
  a0[0xd] = v100;
  a0[0xe] = v101;
  a0[0xf] = v102;
  *a0 = v10._0_8_;
  a0[1] = v10._8_8_;
  a0[2] = v90 as u64;
  a0[3] = v26;
  v8._1_15_ = v94._0_15_;
  v8[0] = v93;
  v7._8_8_ = v92;
  v7._0_8_ = v91;
  *(&mut a0[4] as *mut [u8; 16]) = v7._0_16_;
  *(&mut a0[6] as *mut [u8; 16]) = v8._0_16_;
  if v9._0_8_ != 0 {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v9._8_8_,v9._0_8_ << 4,8);
  }
  if v16 as u8 == 0x7 {
    (**(v108[2] as *mut *mut *const ()))(v112,v109,CONCAT44(v111,v110));
  }
  if v79 != 0 {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v81,v79 * 0x90,8);
  }
  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v82,v80,8);
  v81 = v83;
  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v81,v40,8);
  __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsd3o7nXBhynO_6thread16transcript_index14ThreadSnapshotEBF_(v15);
  return;
}