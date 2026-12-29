// Kuna 1.906 unsafe Rust pseudocode, not original or necessarily buildable source.
// Binary SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// Address: 0x1051d164c
// Symbol: __RNvMsg_NtCsd3o7nXBhynO_6thread16transcript_indexNtB5_8ItemWalk15push_turn_start
// Demangled: <thread::transcript_index::ItemWalk>::push_turn_start

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMsg_NtCsd3o7nXBhynO_6thread16transcript_indexNtB5_8ItemWalk15push_turn_start(mut a0: *mut (), mut a1: *mut u64, mut a2: *mut i64, mut a3: u64, mut a4: u64, mut a5: *mut i64) // return-dupe
{
  let mut v1: u64; // x8
  let mut v2: bool; // tmpzr | w20 | zr
  let mut v3: [u8; 16]; // d0 | q1 | stack - 0xfc18 | stack - 0xfc20 | stack - 0xfc78 | x8
  let mut v4: [u8; 16]; // q0 | stack - 0xfc08 | stack - 0xfc10
  let mut v5: [u8; 16]; // q4 | stack - 0xfbf8 | stack - 0xfc00 | x8
  let mut v6: [u8; 16]; // d0 | q0 | q2 | stack - 0xfbe8 | stack - 0xfbf0
  let mut v7: [u8; 16]; // d1 | q1 | q3 | stack - 0xfbb8 | stack - 0xfbc0
  let mut v8: [u8; 16]; // q0 | stack - 0x64b8 | stack - 0x64c0 | x1:x0
  let mut v9: [u8; 16]; // q0 | stack - 0x64b8 | stack - 0x64c0
  let mut v10: u64; // stack - 0xfc88 | stack - 0xfcd0 | x10 | x9
  let mut v11: u64; // stack - 0xfc80 | stack - 0xfcd8 | x8 | x9
  let mut v12: u64; // stack - 0xfc78 | stack - 0xfce0 | x10 | x8
  let mut v13: u8; // stack - 0xc950 | w19
  let mut v14: i64; // stack - 0xc948 | x22
  let mut v15: u64; // d0 | stack - 0x64c0 | x19 | x8 | x9
  let mut v16: [u8; 8]; // q0 | stack - 0x64c0 | stack - 0xc94c | stack - 0xc950 | stack - 0xfb58 | stack - 0xfb70 | stack - 0xfc50 | stack - 0xfc70 | w19 | w20 | w21 | w8
  let mut v17: u32; // stack - 0xc938 | w8
  let mut v18: [u8; 16]; // d0 | q0 | stack - 0x90 | stack - 0xc948 | stack - 0xfb68 | stack - 0xfb70 | stack - 0xfc70 | x19 | x20 | x22 | x23 | x8
  let mut v19: u64; // stack - 0x3298 | x19 | x8
  let mut v20: u64; // d0 | stack - 0xfc30 | stack - 0xfc88 | stack - 0xfcd0 | x10 | x9
  let mut v21: u64; // d1 | stack - 0x80 | stack - 0xfb58 | w20
  let mut v22: u64; // q1 | stack - 0x78 | stack - 0xfb50
  let mut v23: [u64; 86]; // stack - 0x67c0
  let mut v24: [u8; 24]; // stack - 0x9730
  let mut v25: [u8; 128]; // stack - 0x9700
  let mut v26: *mut i64; // stack - 0xc8d0 | x22
  let mut v27: u64; // d0 | stack - 0x90 | stack - 0xfb68
  let mut v28: [u64; 1597]; // stack - 0x3278 | x0
  let mut v29: [u8; 32]; // stack - 0xc920
  let mut v30: [i64; 77]; // stack - 0xc8a0
  let mut v31: [u64; 1505]; // stack - 0xc638
  let mut v32: [i64; 77]; // stack - 0x9680
  let mut v33: [u64; 1419]; // stack - 0x9418
  let mut v34: bool; // tmpzr | zr
  let mut v35: u8; // stack - 0xfd14 | w0 | w11
  let mut v36: u8; // stack - 0xfd04 | w0 | w20
  let mut v37: u32; // stack - 0xc938 | w0 | w19 | w20 | w21 | w8
  let mut v38: *mut (); // stack - 0xfcc8 | x0 | x11 | x20 | x27
  let mut v39: *mut (); // x0 | x20
  let mut v40: u64; // stack - 0xc8c8 | stack - 0xfc98 | stack - 0xfd28 | x10 | x19 | x22 | x25 | x8 | x9
  let mut v41: *mut i64; // x22 | x23 | x8
  let mut v42: i64; // x8
  let mut v43: u64; // stack - 0x64c0 | stack - 0xfcb0 | stack - 0xfd48 | x17 | x19 | x21 | x8 | x9
  let mut v44: u64; // x8
  let mut v45: u64; // stack - 0xc8c8 | stack - 0xc940 | stack - 0xfb70 | stack - 0xfc98 | stack - 0xfd28 | x0 | x10 | x19 | x22 | x25 | x8 | x9
  let mut v46: *mut u64; // x11
  let mut v47: u32; // w19
  let mut v48: i32; // stack - 0xc950 | stack - 0xfb58 | w19 | w20
  let mut v49: u64; // stack - 0x64c0 | stack - 0x6510 | stack - 0xc948 | x10 | x19 | x20 | x21 | x25 | x28 | x8 | x9
  let mut v50: *mut u64; // stack - 0x64e0 | x1 | x19
  let mut v51: u64; // stack - 0xc8c8 | stack - 0xfc98 | stack - 0xfd28 | x10 | x19 | x22 | x8 | x9
  let mut v52: *mut u64; // stack - 0x64e8 | x11 | x19 | x20 | x8
  let mut v53: *mut *mut i64; // x20 | x25 | x27 | x28
  let mut v54: u32; // stack - 0xc950 | w0 | w19 | w20 | w21 | w8
  let mut v55: u64; // stack - 0x6498 | stack - 0xfcb8 | x21 | x8
  let mut v56: u64; // stack - 0xfce8 | x21 | x9
  let mut v57: i32; // stack - 0xfb58 | w20 | w22
  let mut v58: i64; // stack - 0xc948 | stack - 0xfb68 | stack - 0xfcc8 | x22
  let mut v59: *mut i64; // stack - 0xc8d0 | stack - 0xc948 | x22 | x23
  let mut v60: i64; // stack - 0xc950 | stack - 0xfb60 | stack - 0xfb70 | tmp_ldxn | x19 | x20 | x21 | x22 | x24 | x27 | x8
  let mut v61: i64; // stack - 0xc950 | stack - 0xfb70 | x23 | x24 | x9
  let mut v62: u8; // stack - 0x64a8 | w26
  let mut v63: u64; // stack - 0x64d8 | stack - 0xfc98 | x0 | x20 | x23 | x27 | x8
  let mut v64: *mut u64; // x27
  let mut v65: u64; // stack - 0x64c0 | stack - 0xfd48 | x17 | x8 | x9
  let mut v66: u64; // stack - 0x64b8 | stack - 0xfd40 | x16 | x8
  let mut v67: u64; // stack - 0xfd38 | x10 | x13 | x14
  let mut v68: u64; // stack - 0xfd30 | x12 | x13 | x9
  let mut v69: u64; // stack - 0xc8c8 | stack - 0xfc98 | stack - 0xfd28 | x10 | x19 | x22 | x8 | x9
  let mut v70: *mut i64; // stack - 0xfd20 | x0 | x15 | x20 | x8
  let mut v71: *mut (); // stack - 0xfd10 | x0
  let mut v72: u8; // stack - 0xfd04 | w0 | w12
  let mut v73: u64; // stack - 0x6490 | stack - 0xfd00 | x0 | x10 | x19 | x9
  let mut v74: u64; // stack - 0xc8c8 | stack - 0xfcf0 | x19 | x8 | x9
  let mut v75: u64; // q0 | stack - 0xfc28 | stack - 0xfc80 | stack - 0xfcd8 | x8 | x9
  let mut v76: u64; // stack - 0xfc78 | stack - 0xfce0 | x10 | x8
  let mut v77: [u8; 16]; // q0 | stack - 0xfb70 | stack - 0xfc70
  let mut v78: u32; // stack - 0xc940 | stack - 0xfb60 | stack - 0xfc60 | w8 | w9
  let mut v79: [u8; 16]; // q0 | stack - 0xc950 | stack - 0xfb70 | stack - 0xfc50 | stack - 0xfc70
  let mut v80: u32; // stack - 0xc940 | stack - 0xfc40 | w8
  let mut v81: u64; // d0 | stack - 0xfc30 | stack - 0xfc88
  let mut v82: u64; // q0 | stack - 0xfc28 | stack - 0xfc80
  let mut v83: u64; // stack - 0xfc20 | stack - 0xfc78 | x8
  let mut v84: i64; // d0 | stack - 0xfc18
  let mut v85: i64; // q0 | stack - 0xfc10
  let mut v86: u64; // stack - 0xfc08
  let mut v87: u64; // stack - 0xfc00
  let mut v88: i64; // stack - 0xfbf8 | x8
  let mut v89: u64; // d0 | stack - 0xfbf0
  let mut v90: u64; // q0 | stack - 0xfbe8
  let mut v91: u64; // d0 | d1 | stack - 0xfbe0
  let mut v92: u64; // q0 | q1 | stack - 0xfbd8
  let mut v93: u64; // d0 | d1 | stack - 0xfbd0
  let mut v94: u64; // q0 | q1 | stack - 0xfbc8
  let mut v95: u64; // d1 | stack - 0xfbc0
  let mut v96: u64; // q1 | stack - 0xfbb8
  let mut v97: u64; // d0 | d2 | stack - 0xfbb0
  let mut v98: u64; // q0 | q2 | stack - 0xfba8
  let mut v99: u64; // d0 | d1 | stack - 0xfba0
  let mut v100: u64; // q0 | q1 | stack - 0xfb98
  let mut v101: u64; // d0 | d1 | stack - 0xfb90
  let mut v102: u64; // q0 | q1 | stack - 0xfb88
  let mut v103: u64; // d0 | d1 | stack - 0xfb80
  let mut v104: u64; // q0 | q1 | stack - 0xfb78
  let mut v105: i64; // q0 | stack - 0x88 | stack - 0xc940 | stack - 0xfb60 | stack - 0xfc60 | w8 | x19 | x27
  let mut v106: u64; // stack - 0xfb48 | x9
  let mut v107: u8; // stack - 0xfb40 | w10
  let mut v108: u64; // stack - 0xf060
  let mut v109: u64; // d1 | stack - 0xc93c | stack - 0xc940 | stack - 0xfb60 | stack - 0xfc40 | w8 | x19 | x27
  let mut v110: u32; // stack - 0xc934
  let mut v111: u64; // stack - 0xc900 | x8
  let mut v112: u64; // stack - 0xc8f8 | x8
  let mut v113: u8; // stack - 0xc8f0 | w8
  let mut v114: i64; // stack - 0xc8ef | x8 | x9
  let mut v115: i64; // stack - 0xc8e7 | x10 | x9
  let mut v116: i32; // stack - 0xc8df | w13
  let mut v117: u8; // stack - 0xc8d8 | w8
  let mut v118: u64; // stack - 0xc8c8 | x19 | x8
  let mut v119: u32; // stack - 0x9718 | w8
  let mut v120: u64; // stack - 0x6510 | x25 | x8
  let mut v121: i64; // stack - 0x6508 | x8
  let mut v122: u64; // stack - 0x6500
  let mut v123: u64; // stack - 0x64f8
  let mut v124: u64; // stack - 0x64f0
  let mut v125: *mut u64; // stack - 0x64e8 | x19 | x20
  let mut v126: *mut u64; // stack - 0x64e0 | x1 | x19
  let mut v127: u64; // stack - 0x64d8 | stack - 0xfc98 | x8
  let mut v128: u64; // stack - 0x64d0 | stack - 0xfcb0 | x23 | x3
  let mut v129: u64; // q0 | stack - 0x3298 | stack - 0x64b8 | x8
  let mut v130: u32; // stack - 0x64b0 | stack - 0xc940 | w8 | w9
  let mut v131: u32; // stack - 0x64ac
  let mut v132: u64; // d1 | q1 | stack - 0x3288 | stack - 0x64a8 | w26 | w8 | x2
  let mut v133: [u8; 16]; // q0 | q1 | stack - 0x3280 | stack - 0x6498 | stack - 0x64a0 | x0 | x21
  let mut v134: [u8; 16]; // q1 | stack - 0x6490 | stack - 0xfd00 | x19 | x8
  let mut v135: u64; // d0 | stack - 0x6480
  let mut v136: u64; // q0 | stack - 0x6478
  let mut v137: u64; // d1 | stack - 0x6470
  let mut v138: u64; // q1 | stack - 0x6468
  let mut v139: u64; // d0 | stack - 0x6460
  let mut v140: u64; // q0 | stack - 0x6458
  let mut v141: u64; // d1 | stack - 0x6450
  let mut v142: u64; // q1 | stack - 0x6448
  let mut v143: i64; // stack - 0x61c8 | x8
  let mut v144: i64; // stack - 0x3290 | x8
  let mut v145: u64; // d1 | stack - 0x3288 | x1
  let mut v146: u64; // q1 | stack - 0x3280 | stack - 0x64a0 | x2
  let mut v147: i64; // q0 | stack - 0x88 | stack - 0xfb60
  let mut v148: u64; // d1 | stack - 0x80 | stack - 0xfb58
  let mut v149: u64; // q1 | stack - 0x78 | stack - 0xfb50
  
  v108 = 0;
  v63 = *((a0 as i64 + 0x35d8) as *mut u64);
  v37 = *(&mut a5[3] as *mut u32);
  v70 = &mut a5[4];
  if v37 != 0 { // branch-flip
    v54 = 0;
    v58 = v37 as u64 * 800;
    v53 = &mut v14;
    v60 = 0x3200;
    v41 = &mut a5[4];
    loop {
      __RNvXsq_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_11CursorFrameINtNtNtCs3D23YHuNlAj_7deltadb6client3map15OrderedMapEntryNtNtB1a_13buffer_anchor12BufferAnchorNtNtCsd3o7nXBhynO_6thread15message_segment14MessageSegmentNtNtB2D_16transcript_index17TranscriptSummaryENtB3x_10SeekPrefixNtNtB7_9allocator11RcAllocatorENtNtCs8Mbv00yxnRz_4core5clone5Clone5cloneB2D_(&mut v15,v41);
      if v143 == -2 {
        /* kuna: unstructured goto to label_1051d1750 */ panic!("kuna: unstructured goto to label_1051d1750");
      }
      if v60 == 0 {
        __RNvNtCsaXgZSdqfaJg_8arrayvec8arrayvec12extend_panic(0x1098b57c0);
      }
      v41 = &mut v41[100];
      memcpy(v53,&mut v15,800);
      v54 += 1;
      v53 = &mut v53[100];
      v60 -= 800;
      v58 -= 800;
      if !(v58 != 0) {
        break;
      }
    }
    v54 = v37;
  }
  else {
    v54 = 0;
  }
// label_1051d1750:
  v16._0_4_ = v54;
  memcpy(&mut v15,v16,0x3208);
  v109 = a5[2];
  v60 = *a5;
  if v60 != 0 { // branch-flip
    if v60 != 2 {
      v60 = 1;
      v58 = a5[1]; // crossjump-dupe
    }
  }
  else {
    v58 = a5[1];
  }
  memcpy(&mut v17,&mut v15,0x3208);
  v14 = v58 as *mut i64;
  v16._0_8_ = v60 as [u8; 8];
  v60 = *a2;
  if v60 == 2 {
    (**(a2[1] as *mut *mut *const ()))(&mut v18[8],&mut a2[4],a2[2],a2[3]);
    v60 = 2;
  }
  v18._0_8_ = v60;
  v49 = *((a0 as i64 + 0x34a8) as *mut u64);
  if v49 != 0xffffffffffffffff { // branch-flip
    v55 = *((a0 as i64 + 0x34d0) as *mut u64);
    if v49 == 2 {
      (*(**((a0 as i64 + 0x34b0) as *mut *mut u64) as *mut *const ()))(&mut v19,a0 as i64 + 0x34c8,*((a0 as i64 + 0x34b8) as *mut u64),*((a0 as i64 + 0x34c0) as *mut u64));
    }
    v131 = ((v144 as u64) >> 0x20) as u32;
    v130 = v144 as u32;
    v129 = v19;
    v132 = v145;
    v133._8_8_ = v55;
    v133._0_8_ = v146;
    v134._0_8_ = *((a0 as i64 + 0x34d8) as *mut u64);
    v15 = v49;
  }
  else {
    v15 = 0xffffffffffffffff;
  }
  __RINvMs9_NtCsd3o7nXBhynO_6thread16transcript_indexNtB6_14ThreadSnapshot40source_message_content_range_from_cursorNtB6_10SeekPrefixEB8_(&mut v20,v63,v16,a3,v18,&mut v15);
  v12 = v76;
  v11 = v75;
  v10 = v20;
  v56 = 0;
  v40 = *a1;
  v45 = v40 - 0xf;
  v49 = 0xf;
  if 0xf <= v40 {
    v49 = v45;
  }
  if (v49 <= 0xd && (1 << (v49 & 0x3f) & 0x2c00 != 0)) {
    v63 = *((a0 as i64 + 0x35d8) as *mut u64);
    v55 = *((a0 as i64 + 0x35e0) as *mut u64);
    v37 = *(&mut a5[3] as *mut u32);
    if v37 != 0 { // branch-flip
      v47 = 0;
      v60 = v37 as u64 * 800;
      v53 = &mut v14;
      v58 = 0x3200;
      v41 = &mut a5[4];
      loop {
        __RNvXsq_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_11CursorFrameINtNtNtCs3D23YHuNlAj_7deltadb6client3map15OrderedMapEntryNtNtB1a_13buffer_anchor12BufferAnchorNtNtCsd3o7nXBhynO_6thread15message_segment14MessageSegmentNtNtB2D_16transcript_index17TranscriptSummaryENtB3x_10SeekPrefixNtNtB7_9allocator11RcAllocatorENtNtCs8Mbv00yxnRz_4core5clone5Clone5cloneB2D_(&mut v15,v41);
        v54 = v47;
        if v143 == -2 {
          break;
        }
        if v58 == 0 {
          __RNvNtCsaXgZSdqfaJg_8arrayvec8arrayvec12extend_panic(0x1098b57c0);
        }
        v41 = &mut v41[100];
        memcpy(v53,&mut v15,800);
        v47 += 1;
        v53 = &mut v53[100];
        v58 -= 800;
        v60 -= 800;
        v54 = v37;
        if !(v60 != 0) {
          break;
        }
      }
    }
    else {
      v54 = 0;
    }
    v16._0_4_ = v54;
    memcpy(&mut v15,v16,0x3208);
    v105 = a5[2];
    v60 = *a5;
    if v60 != 0 { // branch-flip
      if v60 != 2 {
        v60 = 1;
        v58 = a5[1]; // crossjump-dupe
      }
    }
    else {
      v58 = a5[1];
    }
    memcpy(&mut v21,&mut v15,0x3208);
    v18._8_8_ = v58;
    v18._0_8_ = v60;
    __RNvMsp_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_11BTreeCursorINtNtNtCs3D23YHuNlAj_7deltadb6client3map15OrderedMapEntryNtNtB1a_13buffer_anchor12BufferAnchorNtNtCsd3o7nXBhynO_6thread15message_segment14MessageSegmentNtNtB2D_16transcript_index17TranscriptSummaryENtB3x_10SeekPrefixNtNtB7_9allocator11RcAllocatorE4nextB2D_(v18);
    v57 = v21 as i32;
    v52 = (v21 & 0xffffffff) as *mut u64;
    if v21 as i32 != 0 { // branch-flip
      v48 = 0;
      v64 = &mut v22;
      v60 = (v21 & 0xffffffff) * 800;
      v53 = &mut v14;
      v58 = 0x3200;
      loop {
        __RNvXsq_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_11CursorFrameINtNtNtCs3D23YHuNlAj_7deltadb6client3map15OrderedMapEntryNtNtB1a_13buffer_anchor12BufferAnchorNtNtCsd3o7nXBhynO_6thread15message_segment14MessageSegmentNtNtB2D_16transcript_index17TranscriptSummaryENtB3x_10SeekPrefixNtNtB7_9allocator11RcAllocatorENtNtCs8Mbv00yxnRz_4core5clone5Clone5cloneB2D_(&mut v15,v64);
        if v143 == -2 {
          /* kuna: unstructured goto to label_1051d1a84 */ panic!("kuna: unstructured goto to label_1051d1a84");
        }
        if v58 == 0 {
          __RNvNtCsaXgZSdqfaJg_8arrayvec8arrayvec12extend_panic(0x1098b57c0);
        }
        v64 = &mut v64[100];
        memcpy(v53,&mut v15,800);
        v48 += 1;
        v53 = &mut v53[100];
        v58 -= 800;
        v60 -= 800;
        if !(v60 != 0) {
          break;
        }
      }
      v48 = v57;
    }
    else {
      v48 = 0;
    }
// label_1051d1a84:
    v16._0_4_ = v48;
    memcpy(&mut v19,v16,0x3208);
    v60 = v105;
    v61 = v18._0_8_; // branch-flip
    if v18._0_8_ != 0 {
      if v18._0_8_ != 2 {
        v58 = v18._8_8_;
        v61 = 1;
      }
    }
    else {
      v58 = v18._8_8_;
    }
    memcpy(&mut v15,v18,0x3220);
    if v132 as u32 != 0 { // branch-flip
      loop {
        v41 = v23[(v132 as u32) as u64 * 100 + 1] as *mut i64;
        if (*v41 != 1 || (v45 = v23[(v132 as u32) as u64 * 100], *(&mut v41[2] as *mut u32) <= v45)) {
          break;
        }
        __RNvMsp_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_11BTreeCursorINtNtNtCs3D23YHuNlAj_7deltadb6client3map15OrderedMapEntryNtNtB1a_13buffer_anchor12BufferAnchorNtNtCsd3o7nXBhynO_6thread15message_segment14MessageSegmentNtNtB2D_16transcript_index17TranscriptSummaryENtB3x_10SeekPrefixNtNtB7_9allocator11RcAllocatorE4nextB2D_(&mut v15);
        v52 = &mut v41[v45 * 0xfe + 4] as *mut u64;
        v49 = 0xf;
        if 0xf <= *v52 {
          v49 = *v52 - 0xf;
        }
        if v49 <= 0x10 {
          if 1 << (v49 & 0x3f) & 0x19320 != 0 { // branch-flip
            __RNvMsB_NtCs3D23YHuNlAj_7deltadb6clientNtB5_14BufferSnapshot22resolve_visible_anchor(v63,&mut v41[v45 * 0xfe + 0xea]);
          }
          else {
            if 1 << (v49 & 0x3f) & 0x2c01 != 0 { // branch-flip
              v49 = 0;
              v8._0_16_ = __RNvMsB_NtCs3D23YHuNlAj_7deltadb6clientNtB5_14BufferSnapshot22resolve_visible_anchor(v63,&mut v41[v45 * 0xfe + 0xea]);
              v50 = SUB168(v8._0_16_,8);
              v45 = SUB168(v8._0_16_,0);
            }
            else {
              if v49 != 1 {
                /* kuna: unstructured goto to label_1051d1b2c */ panic!("kuna: unstructured goto to label_1051d1b2c");
              }
              v49 = 1;
              v8._0_16_ = __RNvMsB_NtCs3D23YHuNlAj_7deltadb6clientNtB5_14BufferSnapshot22resolve_visible_anchor(v63,&mut v41[v45 * 0xfe + 0xea]);
              v50 = SUB168(v8._0_16_,8);
              v45 = SUB168(v8._0_16_,0);
            }
            if v45 & 1 != 0 {
              /* kuna: unstructured goto to label_1051d1bf8 */ panic!("kuna: unstructured goto to label_1051d1bf8");
            }
          }
        }
// label_1051d1b2c:
        if !(v132 as u32 != 0) {
          break;
        }
      }
      v49 = 0xffffffffffffffff;
      v50 = 0x19320 as *mut u64;
    }
    else {
      v49 = 0xffffffffffffffff;
      v50 = &mut v15;
    }
// label_1051d1bf8:
    memcpy(v24,&mut v15,0x3220);
    v14 = v58 as *mut i64;
    v16._0_8_ = v61 as [u8; 8];
    v109 = v60;
    memcpy(&mut v17,&mut v19,0x3208);
    v120 = v49;
    v125 = v52;
    v126 = v50;
    v127 = v63;
    v128 = a3;
    __RNvXNtNtNtCs8Mbv00yxnRz_4core4iter7sources7from_fnINtB2_6FromFnNCINvMs8_NtCsd3o7nXBhynO_6thread16transcript_indexNtB18_14ThreadSnapshot44effective_transcript_boundaries_from_cursorsNtB18_10SeekPrefixE0ENtNtNtB6_6traits8iterator8Iterator4nextB1a_(&mut v15,v16);
    while v15 != 0xffffffffffffffff {
      if v15 < 3 {
        v73 = v134._0_8_;
        if v15 == 2 {
          (**((v129 + 0x20) as *mut *mut *const ()))(v133._0_8_,CONCAT44(v131,v130),v132);
        }
        v37 = v17;
        /* kuna: unstructured goto to label_1051d1cdc */ panic!("kuna: unstructured goto to label_1051d1cdc");
      }
      __RNvXNtNtNtCs8Mbv00yxnRz_4core4iter7sources7from_fnINtB2_6FromFnNCINvMs8_NtCsd3o7nXBhynO_6thread16transcript_indexNtB18_14ThreadSnapshot44effective_transcript_boundaries_from_cursorsNtB18_10SeekPrefixE0ENtNtNtB6_6traits8iterator8Iterator4nextB1a_(&mut v15,v16);
    }
    v73 = __RNvMsB_NtCs3D23YHuNlAj_7deltadb6clientNtB5_14BufferSnapshot3len(v55);
    v37 = v17;
// label_1051d1cdc:
    v17 = v37;
    if v37 != 0 {
      v60 = 0;
      v17 = 0;
      loop {
        if v29[v60] != 0xff {
          (**((*((v30 as i64 + v60) as *mut i64) + 0x20) as *mut *mut *const ()))(*((v30 as i64 + v60 + 0x18) as *mut u64),*((v30 as i64 + v60 + 8) as *mut u64),*((v30 as i64 + v60 + 0x10) as *mut u64));
        }
        if *((v31 as i64 + v60) as *mut u64) != 0xffffffffffffffff && 2 <= *((v31 as i64 + v60) as *mut u64) {
          (**((*((v31 as i64 + v60 + 8) as *mut i64) + 0x20) as *mut *mut *const ()))(*((v31 as i64 + v60 + 0x20) as *mut u64),*((v31 as i64 + v60 + 0x10) as *mut u64),*((v31 as i64 + v60 + 0x18) as *mut u64));
        }
        v60 += 800;
        if !(v37 as u64 * 800 - v60 != 0) {
          break;
        }
      }
    }
    if (v120 != 0xffffffffffffffff && (2 <= v120)) {
      (**((v121 + 0x20) as *mut *mut *const ()))(v124,v122,v123);
    }
    if v119 != 0 {
      v60 = 0;
      loop {
        if v25[v60] != 0xff {
          (**((*((v32 as i64 + v60) as *mut i64) + 0x20) as *mut *mut *const ()))(*((v32 as i64 + v60 + 0x18) as *mut u64),*((v32 as i64 + v60 + 8) as *mut u64),*((v32 as i64 + v60 + 0x10) as *mut u64));
        }
        if *((v33 as i64 + v60) as *mut u64) != 0xffffffffffffffff && 2 <= *((v33 as i64 + v60) as *mut u64) {
          (**((*((v33 as i64 + v60 + 8) as *mut i64) + 0x20) as *mut *mut *const ()))(*((v33 as i64 + v60 + 0x20) as *mut u64),*((v33 as i64 + v60 + 0x10) as *mut u64),*((v33 as i64 + v60 + 0x18) as *mut u64));
        }
        v60 += 800;
        if !(v119 as u64 * 800 - v60 != 0) {
          break;
        }
      }
    }
    v40 = *a1;
    v45 = v40 - 0xf;
    v56 = 1;
  }
  v51 = 0;
  v49 = 0xf;
  if 0xf <= v40 {
    v49 = v45;
  }
  v41 = 0x2 as *mut i64;
  v38 = 0x1 as *mut ();
  if 0xb <= (v49 as i64) { // branch-flip
    if v49 == 0xb {
      v60 = 0x21;
      v61 = 0x20;
// label_1051d1e8c:
      v41 = (*((a1 as i64 + v61) as *mut u8) as u64) as *mut i64;
      v18._0_16_ = *((a1 as i64 + v60) as *mut [u8; 16]);
      v105 = CONCAT44(v105._4_4_,*(((a1 as i64 + v60) as *mut [u8; 16])[1] as *mut u32));
      /* kuna: unstructured goto to label_1051d1ea8 */ panic!("kuna: unstructured goto to label_1051d1ea8");
    }
    v74 = 0;
    if v49 == 0xd {
      v60 = 0x119;
      v61 = 0x118;
      /* kuna: unstructured goto to label_1051d1e8c */ panic!("kuna: unstructured goto to label_1051d1e8c");
    }
  }
  else {
    if v49 == 0 {
      v60 = 0x32a;
      v61 = 0x329;
      /* kuna: unstructured goto to label_1051d1e8c */ panic!("kuna: unstructured goto to label_1051d1e8c");
    }
    v74 = 0;
    if v49 != 10 {
      /* kuna: unstructured goto to label_1051d20d4 */ panic!("kuna: unstructured goto to label_1051d20d4");
    }
// label_1051d1ea8:
    v63 = *((a0 as i64 + 0x35d8) as *mut u64);
    __RNvMs8_NtCsd3o7nXBhynO_6thread16transcript_indexNtB5_14ThreadSnapshot36draft_group_root_for_located_message(v16,v63,&mut a1[0xe6],a3);
    v13 = v16[0];
    if (v16[0] != 0xff && (v16[0] == *(&mut a1[0xe6] as *mut u8))) {
      v37 = __RNvXs2M_NtCs3D23YHuNlAj_7deltadb7historyNtB6_8BufferIdNtNtCs8Mbv00yxnRz_4core3cmp9PartialEq2eq(&mut v14,&mut a1[0xe7]);
      if (v13 != 0x2 || (v37 == 0)) {
        v54 = 0;
        if v13 != 0x2 {
          v54 = v37;
        }
        if v54 & 1 != 0 {
// label_1051d1f7c:
          v135 = a1[0xee];
          v136 = a1[0xef];
          v137 = a1[0xf0];
          v138 = a1[0xf1];
          v139 = a1[0xf2];
          v140 = a1[0xf3];
          v141 = a1[0xf4];
          v142 = a1[0xf5];
          v15 = a1[0xe6];
          v129 = a1[0xe7];
          v132 = a1[0xe9];
          v131 = (a1[0xe8] >> 0x20) as u32;
          v130 = a1[0xe8] as u32;
          v133._0_16_ = *(&mut a1[0xea] as *mut [u8; 16]);
          v134._0_16_ = *(&mut a1[0xec] as *mut [u8; 16]);
          __RINvMs8_NtCsd3o7nXBhynO_6thread16transcript_indexNtB6_14ThreadSnapshot31resolve_draft_group_for_segmentuEB8_(v16,v63,&mut v15,a3,a1);
          v63 = 0;
          v49 = v118 * 0x15;
          v59 = v41;
          if (SUB168(ZEXT816(v118) * ZEXT816(0x15),8) != 0 || ((v49 as i64) <= -1)) {
// label_1051d200c:
            __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(v63,v49);
// label_1051d2018:
            v74 = 0;
            v38 = 0x1 as *mut ();
          }
          else {
            v59 = v26;
            if v49 == 0 {
              /* kuna: unstructured goto to label_1051d2018 */ panic!("kuna: unstructured goto to label_1051d2018");
            }
            __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
            v63 = 1;
            v38 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v49,1) as *mut ();
            if v38 == core::ptr::null_mut__ {
              /* kuna: unstructured goto to label_1051d200c */ panic!("kuna: unstructured goto to label_1051d200c");
            }
            v74 = v118;
          }
          if v118 != 0 {
            memcpy(v38,&mut v59[2],v49);
          }
          v60 = *v59;
          *v59 = v60 + -1;
          LORelease();
          if v60 == 1 {
            DataMemoryBarrier(2,1);
            __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcSNtNtCs3D23YHuNlAj_7deltadb5delta7ActorIdE9drop_slowCsd3o7nXBhynO_6thread(&mut v26);
          }
          v51 = v118;
          /* kuna: unstructured goto to label_1051d20d4 */ panic!("kuna: unstructured goto to label_1051d20d4");
        }
      }
      else if ((v117 == *(&mut a1[0xf5] as *mut u8) && (v112 == a1[0xf1])) && (v113 == *(&mut a1[0xf2] as *mut u8))) {
        if v113 != b'\0' { // branch-flip
          if v115 == *((a1 as i64 + 0x799) as *mut i64) && v114 == *((a1 as i64 + 0x791) as *mut i64) {
// label_1051d20a0:
            if (v111 == a1[0xf0] && (v16[1] == *((a1 as i64 + 0x731) as *mut u8))) {
              /* kuna: unstructured goto to label_1051d1f7c */ panic!("kuna: unstructured goto to label_1051d1f7c");
            }
          }
        }
        else if (v114 == *((a1 as i64 + 0x791) as *mut i64) && v115 == *((a1 as i64 + 0x799) as *mut i64)) && v116 == *((a1 as i64 + 0x7a1) as *mut i32) {
          /* kuna: unstructured goto to label_1051d20a0 */ panic!("kuna: unstructured goto to label_1051d20a0");
        }
      }
    }
    v74 = 0;
    v38 = 0x1 as *mut ();
    v51 = 0;
  }
// label_1051d20d4:
  v37 = *(&mut a5[3] as *mut u32);
  v49 = v37 as u64;
  if v37 != 0 { // branch-flip
    v54 = 0;
    v60 = v37 as u64 * 800;
    v53 = &mut v14;
    v61 = 0x3200;
    v59 = &mut a5[4];
    loop {
      __RNvXsq_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_11CursorFrameINtNtNtCs3D23YHuNlAj_7deltadb6client3map15OrderedMapEntryNtNtB1a_13buffer_anchor12BufferAnchorNtNtCsd3o7nXBhynO_6thread15message_segment14MessageSegmentNtNtB2D_16transcript_index17TranscriptSummaryENtB3x_10SeekPrefixNtNtB7_9allocator11RcAllocatorENtNtCs8Mbv00yxnRz_4core5clone5Clone5cloneB2D_(&mut v15,v59);
      if v143 == -2 {
        /* kuna: unstructured goto to label_1051d219c */ panic!("kuna: unstructured goto to label_1051d219c");
      }
      if v61 == 0 {
        __RNvNtCsaXgZSdqfaJg_8arrayvec8arrayvec12extend_panic(0x1098b57c0);
      }
      v59 = &mut v59[100];
      memcpy(v53,&mut v15,800);
      v54 += 1;
      v53 = &mut v53[100];
      v61 -= 800;
      v60 -= 800;
      if !(v60 != 0) {
        break;
      }
    }
    v54 = v37;
  }
  else {
    v54 = 0;
  }
// label_1051d219c:
  v16._0_4_ = v54;
  memcpy(&mut v15,v16,0x3208);
  v45 = a5[2];
  v60 = *a5;
  if v60 != 0 { // branch-flip
    if v60 != 2 {
      v60 = 1;
      v49 = a5[1]; // crossjump-dupe
    }
  }
  else {
    v49 = a5[1];
  }
  memcpy(&mut v17,&mut v15,0x3208);
  v14 = v49 as *mut i64;
  v16._0_8_ = v60 as [u8; 8];
  v109 = v45;
  v35 = __RNvMs9_NtCsd3o7nXBhynO_6thread16transcript_indexNtB5_14ThreadSnapshot36assistant_turn_continues_from_cursor(v16);
  v36 = __RNvMs8_NtCsd3o7nXBhynO_6thread16transcript_indexNtB5_14ThreadSnapshot27is_draft_group_continuation(*((a0 as i64 + 0x35d8) as *mut u64),&mut a1[0xe6]);
  v77._0_16_ = v18._0_16_;
  v78 = v105 as u32;
  v57 = v41 as i32;
  if v57 != 2 {
    v16._0_16_ = v18._0_16_;
    v109 = CONCAT44(v109._4_4_,v105 as u32);
  }
  v63 = 0;
  v49 = v51 * 0x15;
  if (SUB168(ZEXT816(v51) * ZEXT816(0x15),8) != 0 || (v72 = v36, (v49 as i64) <= -1)) {
// label_1051d2304:
    __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(v63,v49);
    v60 = v42;
    v52 = v46;
// label_1051d2310:
    if v60 != 1 {
      v19 = 0xffffffffffffffff;
      v60 = *a2;
      /* kuna: unstructured goto to label_1051d23b8 */ panic!("kuna: unstructured goto to label_1051d23b8");
    }
    v36 = *((a0 as i64 + 0x35f8) as *mut u8);
    v45 = *((a0 as i64 + 0x33f8) as *mut u64);
    if v45 == 2 {
      (*(**((a0 as i64 + 0x3400) as *mut *mut u64) as *mut *const ()))(v16,a0 as i64 + 0x3418,*((a0 as i64 + 0x3408) as *mut u64),*((a0 as i64 + 0x3410) as *mut u64));
      v52 = &mut v19;
    }
    v40 = *((a0 as i64 + 0x33f0) as *mut u64);
    v19 = v45;
    *(&mut v52[1] as *mut [u8; 16]) = v16._0_16_;
    v52[3] = v109;
    v52[4] = CONCAT44(v110,v17);
    v52[5] = v40;
    *(&mut v52[6] as *mut u8) = v36;
    if *a2 == 0 {
      /* kuna: unstructured goto to label_1051d23bc */ panic!("kuna: unstructured goto to label_1051d23bc");
    }
// label_1051d22f4:
    v62 = 0;
    v45 = 0;
    v2 = 1;
  }
  else {
    if v49 != 0 { // branch-flip
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v63 = 1;
      v71 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v49,1) as *mut ();
      v45 = v51;
      if v71 == core::ptr::null_mut__ {
        /* kuna: unstructured goto to label_1051d2304 */ panic!("kuna: unstructured goto to label_1051d2304");
      }
    }
    else {
      v69 = 0;
      v71 = 0x1 as *mut ();
      v45 = v69;
    }
    v69 = v45;
    if v51 != 0 {
      memcpy(v71,v38,v49);
    }
    v52 = &mut v19;
    v79._0_16_ = v16._0_16_;
    v80 = v109 as u32;
    v67 = *((a0 as i64 + 0x10) as *mut u64);
    v68 = *((a0 as i64 + 0x18) as *mut u64);
    v60 = *((a0 as i64 + 0x33e0) as *mut i64);
    if v60 != 2 {
      /* kuna: unstructured goto to label_1051d2310 */ panic!("kuna: unstructured goto to label_1051d2310");
    }
    v19 = 0xffffffffffffffff;
    v60 = *a2;
// label_1051d23b8:
    v19 = 0xffffffffffffffff;
    v45 = 0xffffffffffffffff;
    if v60 != 0 {
      /* kuna: unstructured goto to label_1051d22f4 */ panic!("kuna: unstructured goto to label_1051d22f4");
    }
// label_1051d23bc:
    v63 = *((a0 as i64 + 0x35d8) as *mut u64);
    if v45 != 2 { // branch-flip
      if v45 != 0xffffffffffffffff {
        /* kuna: unstructured goto to label_1051d2420 */ panic!("kuna: unstructured goto to label_1051d2420");
      }
      v18._0_8_ = 0xffffffffffffffff;
      v37 = *(&mut a5[3] as *mut u32);
      if v37 != 0 {
        /* kuna: unstructured goto to label_1051d2450 */ panic!("kuna: unstructured goto to label_1051d2450");
      }
// label_1051d23ec:
      v54 = 0;
      v59 = v41;
    }
    else {
      (**(v52[1] as *mut *mut *const ()))(&mut v27,v28,v52[2],v52[3]);
      v52 = &mut v19;
// label_1051d2420:
      v106 = v52[5];
      v107 = *(&mut v52[6] as *mut u8);
      v105 = v147;
      v21 = v148;
      v22 = v149;
      v18._8_8_ = v27;
      v18._0_8_ = v45;
      v37 = *(&mut a5[3] as *mut u32);
      if v37 == 0 {
        /* kuna: unstructured goto to label_1051d23ec */ panic!("kuna: unstructured goto to label_1051d23ec");
      }
// label_1051d2450:
      v54 = 0;
      v59 = (v37 as u64 * 800) as *mut i64;
      v53 = &mut v14;
      v60 = 0x3200;
      loop {
        __RNvXsq_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_11CursorFrameINtNtNtCs3D23YHuNlAj_7deltadb6client3map15OrderedMapEntryNtNtB1a_13buffer_anchor12BufferAnchorNtNtCsd3o7nXBhynO_6thread15message_segment14MessageSegmentNtNtB2D_16transcript_index17TranscriptSummaryENtB3x_10SeekPrefixNtNtB7_9allocator11RcAllocatorENtNtCs8Mbv00yxnRz_4core5clone5Clone5cloneB2D_(&mut v15,v70);
        if v143 == -2 {
          /* kuna: unstructured goto to label_1051d24e4 */ panic!("kuna: unstructured goto to label_1051d24e4");
        }
        if v60 == 0 {
          __RNvNtCsaXgZSdqfaJg_8arrayvec8arrayvec12extend_panic(0x1098b57c0);
        }
        v70 = &mut v70[100];
        memcpy(v53,&mut v15,800);
        v54 += 1;
        v53 = &mut v53[100];
        v60 -= 800;
        v59 = &mut v59[-100];
        if !(v59 != core::ptr::null_mut__) {
          break;
        }
      }
      v54 = v37;
// label_1051d24e4:
    }
    v16._0_4_ = v54;
    memcpy(&mut v15,v16,0x3208);
    v45 = a5[2];
    v60 = *a5;
    if v60 != 0 { // branch-flip
      if v60 != 2 {
        v60 = 1;
        v59 = a5[1] as *mut i64; // crossjump-dupe
      }
    }
    else {
      v59 = a5[1] as *mut i64;
    }
    memcpy(&mut v17,&mut v15,0x3208);
    v14 = v59;
    v16._0_8_ = v60 as [u8; 8];
    v109 = v45;
    __RNvNtCsd3o7nXBhynO_6thread16transcript_index34user_separator_storage_from_cursor(&mut v15,v63,a1,a3,v18,v16);
    v65 = v15;
    v66 = v129;
    v70 = CONCAT44(v131,v130) as *mut i64;
    v34 = v132 as u8 != 2;
    v62 = v132 as u8;
    if !v34 {
      v62 = 0;
    }
    v2 = !v34;
    v45 = v34 as u64;
    v52 = &mut v19;
  }
  v60 = 0xf;
  if 0xf <= *a1 {
    v60 = *a1 - 0xf;
  }
  v36 = SUB81(v41,0);
  if (v60 != 0xd && ((v60 != 0 || (*(&mut a1[0x35] as *mut u8) == 0xff)))) {
    if ((*v52 == 0 && (*(&mut v52[6] as *mut u8) & 1 != 0)) && (v40 = v52[5], v40 < a3)) {
      if v57 != 2 {
        v16._0_16_ = v79._0_16_;
        v109 = CONCAT44(v109._4_4_,v80);
      }
      if v49 != 0 { // branch-flip
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
        v39 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v49,1) as *mut ();
        v45 = v51;
        if v39 == core::ptr::null_mut__ {
          __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,v49); // return-dupe, warn: funcboundflow: fall-through reached the next function entry; truncating flow here
        }
      }
      else {
        v39 = 0x1 as *mut ();
        v45 = 0;
      }
      if v51 != 0 {
        memcpy(v39,v71,v49);
      }
      v129 = SUB168(v16._0_16_,8);
      v15 = SUB168(v16._0_16_,0);
      v130 = v109 as u32;
      v49 = *((a0 as i64 + 0x35d0) as *mut u64);
      v43 = *((a0 as i64 + 0x35b8) as *mut u64);
      if v49 == v43 {
        __RNvMs3_NtNtCshxvaOLs88l5_5alloc11collections9vec_dequeINtB5_8VecDequeTINtNtNtCs8Mbv00yxnRz_4core3ops5range5RangejENtNtCsd3o7nXBhynO_6thread16transcript_index17TranscriptItemRefEE4growB1S_(a0 as i64 + 0x35b8);
        v49 = *((a0 as i64 + 0x35d0) as *mut u64);
        v43 = *((a0 as i64 + 0x35b8) as *mut u64);
      }
      *((a0 as i64 + 0x35d0) as *mut u64) = v49 + 1;
      v49 = *((a0 as i64 + 0x35c8) as *mut i64) + v49;
      v44 = 0;
      if v43 <= v49 {
        v44 = v43;
      }
      v52 = (*((a0 as i64 + 0x35c0) as *mut i64) + (v49 - v44) * 0xd8) as *mut u64;
      *v52 = v40;
      v52[1] = a3;
      v52[2] = dat_106fe7120;
      v52[3] = dat_106fe7128;
      v52[4] = v40;
      v52[5] = a3;
      v52[6] = v10;
      v52[7] = v11;
      v52[8] = v12;
      v52[9] = v56;
      v52[10] = v73;
      v52[0xb] = v45;
      v52[0xc] = v39 as u64;
      v52[0xd] = v51;
      v52[0xe] = a1 as u64;
      *(&mut v52[0xf] as *mut u8) = v35;
      *((v52 as i64 + 0x79) as *mut u8) = v72;
      *((v52 as i64 + 0x7a) as *mut u8) = v36;
      v9._8_8_ = v129;
      v9._0_8_ = v15;
      *((v52 as i64 + 0x7b) as *mut [u8; 16]) = v9._0_16_;
      *((v52 as i64 + 0x8b) as *mut u32) = v130;
      v52[0x12] = v67;
      v52[0x13] = v68;
      *(&mut v52[0x14] as *mut u8) = 1;
      /* kuna: unstructured goto to label_1051d2b3c */ panic!("kuna: unstructured goto to label_1051d2b3c");
    }
    if a3 == 0 {
      /* kuna: unstructured goto to label_1051d2b3c */ panic!("kuna: unstructured goto to label_1051d2b3c");
    }
    v40 = v51;
    if (a3 != 2 || (v63 = *((a0 as i64 + 0x35e0) as *mut u64), __RNvMsB_NtCs3D23YHuNlAj_7deltadb6clientNtB5_14BufferSnapshot10matches_at(v63,0,__n_nmissing_required_field__insertion_idmissing_required_field__offsetmissing_required_field__assistant_turnmissing_required_field__ownermissing_required_field__insert_anchormissing_required_field__requested_bymissing_required_field__requested_atmissing_required_field__binding_idmissing_required_field__epochmissing_required_field__producermissing_required_field__retry_atmissing_required_field__attemptinternal_error__entered_unreachable_code__only_shells_are_capturedassistanta_recorded_label_without_a_live_replica_must_be_a_worktree_ref_nfailed_to_anchor_the_assistant_turnfailed_to_anchor_the_assistant_write_cursora_recorded_thought_keeps_its_segment_anchoredited_buffer_offsets_are_validnew_buffer_offsets_are_validrecorded_tool_has_no_ACP_state_,2) & 1 == 0)) {
      v63 = *((a0 as i64 + 0x35e0) as *mut u64);
      if (__RNvMsB_NtCs3D23YHuNlAj_7deltadb6clientNtB5_14BufferSnapshot17line_start_offset(v63,a3 - 1) != a3 - 1 || (v63 = *((a0 as i64 + 0x35e0) as *mut u64), __RNvMsB_NtCs3D23YHuNlAj_7deltadb6clientNtB5_14BufferSnapshot10matches_at(v63,a3 - 1,__nfailed_to_anchor_the_assistant_turnfailed_to_anchor_the_assistant_write_cursora_recorded_thought_keeps_its_segment_anchoredited_buffer_offsets_are_validnew_buffer_offsets_are_validrecorded_tool_has_no_ACP_state_,1) == 0)) {
        /* kuna: unstructured goto to label_1051d2b3c */ panic!("kuna: unstructured goto to label_1051d2b3c");
      }
      v43 = a3 - 1;
      if !v2 {
        v43 = v65;
      }
      if v57 != 2 {
        v16._0_16_ = v79._0_16_;
        v109 = CONCAT44(v109._4_4_,v80);
      }
      if v49 != 0 { // branch-flip
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
        v39 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v49,1) as *mut ();
        if v39 == core::ptr::null_mut__ {
          __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,v49);
        }
      }
      else {
        v40 = 0;
        v39 = 0x1 as *mut ();
      }
      if v51 != 0 {
        memcpy(v39,v71,v49);
      }
      v129 = SUB168(v16._0_16_,8);
      v15 = SUB168(v16._0_16_,0);
      v130 = v109 as u32;
      v49 = *((a0 as i64 + 0x35d0) as *mut u64);
      v44 = *((a0 as i64 + 0x35b8) as *mut u64);
      if v49 == v44 {
        __RNvMs3_NtNtCshxvaOLs88l5_5alloc11collections9vec_dequeINtB5_8VecDequeTINtNtNtCs8Mbv00yxnRz_4core3ops5range5RangejENtNtCsd3o7nXBhynO_6thread16transcript_index17TranscriptItemRefEE4growB1S_(a0 as i64 + 0x35b8);
        v49 = *((a0 as i64 + 0x35d0) as *mut u64);
        v44 = *((a0 as i64 + 0x35b8) as *mut u64);
      }
      *((a0 as i64 + 0x35d0) as *mut u64) = v49 + 1;
      v49 = *((a0 as i64 + 0x35c8) as *mut i64) + v49;
      v1 = 0;
      if v44 <= v49 {
        v1 = v44;
      }
      v52 = (*((a0 as i64 + 0x35c0) as *mut i64) + (v49 - v1) * 0xd8) as *mut u64;
      *v52 = v43;
      v52[1] = a3;
    }
    else {
      if v57 != 2 {
        v16._0_16_ = v79._0_16_;
        v109 = CONCAT44(v109._4_4_,v80);
      }
      if v49 != 0 { // branch-flip
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
        v39 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v49,1) as *mut ();
        if v39 == core::ptr::null_mut__ {
          __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,v49);
        }
      }
      else {
        v40 = 0;
        v39 = 0x1 as *mut ();
      }
      if v51 != 0 {
        memcpy(v39,v71,v49);
      }
      v129 = SUB168(v16._0_16_,8);
      v15 = SUB168(v16._0_16_,0);
      v130 = v109 as u32;
      v49 = *((a0 as i64 + 0x35d0) as *mut u64);
      v43 = *((a0 as i64 + 0x35b8) as *mut u64);
      if v49 == v43 {
        __RNvMs3_NtNtCshxvaOLs88l5_5alloc11collections9vec_dequeINtB5_8VecDequeTINtNtNtCs8Mbv00yxnRz_4core3ops5range5RangejENtNtCsd3o7nXBhynO_6thread16transcript_index17TranscriptItemRefEE4growB1S_(a0 as i64 + 0x35b8);
        v49 = *((a0 as i64 + 0x35d0) as *mut u64);
        v43 = *((a0 as i64 + 0x35b8) as *mut u64);
      }
      *((a0 as i64 + 0x35d0) as *mut u64) = v49 + 1;
      v49 = *((a0 as i64 + 0x35c8) as *mut i64) + v49;
      v44 = 0;
      if v43 <= v49 {
        v44 = v43;
      }
      v52 = (*((a0 as i64 + 0x35c0) as *mut i64) + (v49 - v44) * 0xd8) as *mut u64;
      *v52 = dat_106fed4f0;
      v52[1] = dat_106fed4f8;
    }
    v52[2] = 2;
    v52[3] = v45;
    v52[4] = v66;
    v52[5] = v70 as u64;
    v52[6] = v10;
    v52[7] = v11;
    v52[8] = v12;
    v52[9] = v56;
    v52[10] = v73;
    v52[0xb] = v40;
    v52[0xc] = v39 as u64;
    v52[0xd] = v51;
    v52[0xe] = a1 as u64;
    *(&mut v52[0xf] as *mut u8) = v35;
    *((v52 as i64 + 0x79) as *mut u8) = v72;
    *((v52 as i64 + 0x7a) as *mut u8) = v36;
    *((v52 as i64 + 0x8b) as *mut u32) = v130;
    v8._8_8_ = v129;
    v8._0_8_ = v15;
  }
  else {
    if v2 {
      /* kuna: unstructured goto to label_1051d2b3c */ panic!("kuna: unstructured goto to label_1051d2b3c");
    }
    if v57 != 2 {
      v16._0_16_ = v79._0_16_;
      v109 = CONCAT44(v109._4_4_,v80);
    }
    if v49 != 0 { // branch-flip
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v39 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v49,1) as *mut ();
      v45 = v51;
      if v39 == core::ptr::null_mut__ {
        __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,v49);
      }
    }
    else {
      v39 = 0x1 as *mut ();
      v45 = 0;
    }
    if v51 != 0 {
      memcpy(v39,v71,v49);
    }
    v129 = SUB168(v16._0_16_,8);
    v15 = SUB168(v16._0_16_,0);
    v130 = v109 as u32;
    v49 = *((a0 as i64 + 0x35d0) as *mut u64);
    v40 = *((a0 as i64 + 0x35b8) as *mut u64);
    if v49 == v40 {
      __RNvMs3_NtNtCshxvaOLs88l5_5alloc11collections9vec_dequeINtB5_8VecDequeTINtNtNtCs8Mbv00yxnRz_4core3ops5range5RangejENtNtCsd3o7nXBhynO_6thread16transcript_index17TranscriptItemRefEE4growB1S_(a0 as i64 + 0x35b8);
      v49 = *((a0 as i64 + 0x35d0) as *mut u64);
      v40 = *((a0 as i64 + 0x35b8) as *mut u64);
    }
    *((a0 as i64 + 0x35d0) as *mut u64) = v49 + 1;
    v49 = *((a0 as i64 + 0x35c8) as *mut i64) + v49;
    v43 = 0;
    if v40 <= v49 {
      v43 = v40;
    }
    v52 = (*((a0 as i64 + 0x35c0) as *mut i64) + (v49 - v43) * 0xd8) as *mut u64;
    *v52 = v65;
    v52[1] = a3;
    v52[2] = dat_106fe7120;
    v52[3] = dat_106fe7128;
    v52[4] = v66;
    v52[5] = v70 as u64;
    v52[6] = v10;
    v52[7] = v11;
    v52[8] = v12;
    v52[9] = v56;
    v52[10] = v73;
    v52[0xb] = v45;
    v52[0xc] = v39 as u64;
    v52[0xd] = v51;
    v52[0xe] = a1 as u64;
    *(&mut v52[0xf] as *mut u8) = v35;
    *((v52 as i64 + 0x79) as *mut u8) = v72;
    *((v52 as i64 + 0x7a) as *mut u8) = v36;
    *((v52 as i64 + 0x8b) as *mut u32) = v130;
    v8._8_8_ = v129;
    v8._0_8_ = v15;
  }
  *((v52 as i64 + 0x7b) as *mut [u8; 16]) = v8._0_16_;
  v52[0x12] = v67;
  v52[0x13] = v68;
  *(&mut v52[0x14] as *mut u8) = v62 & 1;
// label_1051d2b3c:
  v49 = *((a0 as i64 + 0x35d0) as *mut u64);
  v45 = *((a0 as i64 + 0x35b8) as *mut u64);
  if v49 == v45 {
    __RNvMs3_NtNtCshxvaOLs88l5_5alloc11collections9vec_dequeINtB5_8VecDequeTINtNtNtCs8Mbv00yxnRz_4core3ops5range5RangejENtNtCsd3o7nXBhynO_6thread16transcript_index17TranscriptItemRefEE4growB1S_(a0 as i64 + 0x35b8);
    v49 = *((a0 as i64 + 0x35d0) as *mut u64);
    v45 = *((a0 as i64 + 0x35b8) as *mut u64);
  }
  *((a0 as i64 + 0x35d0) as *mut u64) = v49 + 1;
  v49 = *((a0 as i64 + 0x35c8) as *mut i64) + v49;
  v40 = 0;
  if v45 <= v49 {
    v40 = v45;
  }
  v52 = (*((a0 as i64 + 0x35c0) as *mut i64) + (v49 - v40) * 0xd8) as *mut u64;
  *v52 = a3;
  v52[1] = a3;
  v52[2] = 3;
  v52[3] = v10;
  v52[4] = v11;
  v52[5] = v12;
  v52[6] = v56;
  v52[7] = v73;
  v52[8] = v74;
  v52[9] = v38 as u64;
  v52[10] = v51;
  v52[0xb] = a1 as u64;
  *(&mut v52[0xc] as *mut u8) = v35;
  *((v52 as i64 + 0x61) as *mut u8) = v72;
  *((v52 as i64 + 0x62) as *mut u8) = v36;
  *((v52 as i64 + 99) as *mut [u8; 16]) = v77._0_16_;
  *((v52 as i64 + 0x73) as *mut u32) = v78;
  __RNvMs8_NtCsd3o7nXBhynO_6thread16transcript_indexNtB5_14ThreadSnapshot29message_enclosure_for_segment(v16,*((a0 as i64 + 0x35d8) as *mut u64),a1,a3);
  *((a0 as i64 + 0x35f8) as *mut u8) = SUB161(v16._0_16_,0);
  v97 = a1[0xee];
  v98 = a1[0xef];
  v99 = a1[0xf0];
  v100 = a1[0xf1];
  v101 = a1[0xf2];
  v102 = a1[0xf3];
  v103 = a1[0xf4];
  v104 = a1[0xf5];
  v89 = a1[0xe6];
  v90 = a1[0xe7];
  v91 = a1[0xe8];
  v92 = a1[0xe9];
  v93 = a1[0xea];
  v94 = a1[0xeb];
  v95 = a1[0xec];
  v96 = a1[0xed];
  v84 = *a2;
  v85 = a2[1];
  v88 = a2[4];
  v87 = SUB168(*(&mut a2[2] as *mut [u8; 16]),8);
  v86 = SUB168(*(&mut a2[2] as *mut [u8; 16]),0);
  v83 = v76;
  v81 = v20;
  v82 = v75;
  if (*((a0 as i64 + 0x33e0) as *mut i64) != 2 && (2 <= *((a0 as i64 + 0x33f8) as *mut u64))) {
    (**((*((a0 as i64 + 0x3400) as *mut i64) + 0x20) as *mut *mut *const ()))(*((a0 as i64 + 0x3418) as *mut u64),*((a0 as i64 + 0x3408) as *mut u64),*((a0 as i64 + 0x3410) as *mut u64));
  }
  v7._8_8_ = v96;
  v7._0_8_ = v95;
  *((a0 as i64 + 0x3460) as *mut u64) = v97;
  *((a0 as i64 + 0x3468) as *mut u64) = v98;
  *((a0 as i64 + 0x3470) as *mut u64) = v99;
  *((a0 as i64 + 0x3478) as *mut u64) = v100;
  *((a0 as i64 + 0x3480) as *mut u64) = v101;
  *((a0 as i64 + 0x3488) as *mut u64) = v102;
  *((a0 as i64 + 0x3490) as *mut u64) = v103;
  *((a0 as i64 + 0x3498) as *mut u64) = v104;
  v5._8_8_ = v88;
  v5._0_8_ = v87;
  v6._8_8_ = v90;
  v6._0_8_ = v89;
  *((a0 as i64 + 0x3420) as *mut [u8; 16]) = v6._0_16_;
  *((a0 as i64 + 0x3430) as *mut u64) = v91;
  *((a0 as i64 + 0x3438) as *mut u64) = v92;
  *((a0 as i64 + 0x3440) as *mut u64) = v93;
  *((a0 as i64 + 0x3448) as *mut u64) = v94;
  *((a0 as i64 + 0x3450) as *mut [u8; 16]) = v7._0_16_;
  v3._8_8_ = v84;
  v3._0_8_ = v83;
  *((a0 as i64 + 0x33e0) as *mut u64) = v81;
  *((a0 as i64 + 0x33e8) as *mut u64) = v82;
  *((a0 as i64 + 0x33f0) as *mut [u8; 16]) = v3._0_16_;
  v4._8_8_ = v86;
  v4._0_8_ = v85;
  *((a0 as i64 + 0x3400) as *mut [u8; 16]) = v4._0_16_;
  *((a0 as i64 + 0x3410) as *mut [u8; 16]) = v5._0_16_;
  *((a0 as i64 + 0x34a0) as *mut u64) = a3;
  *((a0 as i64 + 0x10) as *mut u64) = 1;
  *((a0 as i64 + 0x18) as *mut u64) = a3;
  __RNvMsg_NtCsd3o7nXBhynO_6thread16transcript_indexNtB5_8ItemWalk10push_prose(a0,a3,a4);
  if (v19 != 0xffffffffffffffff && (2 <= v19)) {
    (**((v144 + 0x20) as *mut *mut *const ()))(v28[0],v145,v146);
  }
  if v69 != 0 {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v71,v69 * 0x15,1);
  }
  v37 = *(&mut a5[3] as *mut u32);
  if v37 == 0 {
    return;
  }
  v60 = 0;
  loop {
    if *((a5 as i64 + v60 + 0x30) as *mut u8) != 0xff {
      (**((*((a5 as i64 + v60 + 0xb0) as *mut i64) + 0x20) as *mut *mut *const ()))(*((a5 as i64 + v60 + 200) as *mut u64),*((a5 as i64 + v60 + 0xb8) as *mut u64),*((a5 as i64 + v60 + 0xc0) as *mut u64));
    }
    v49 = *((a5 as i64 + v60 + 0x318) as *mut u64);
    if v49 != 0xffffffffffffffff && 2 <= v49 {
      (**((*((a5 as i64 + v60 + 800) as *mut i64) + 0x20) as *mut *mut *const ()))(*((a5 as i64 + v60 + 0x338) as *mut u64),*((a5 as i64 + v60 + 0x328) as *mut u64),*((a5 as i64 + v60 + 0x330) as *mut u64));
    }
    v60 += 800;
    if !(v37 as u64 * 800 - v60 != 0) {
      break;
    }
  }
  return;
}