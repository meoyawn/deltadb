// Kuna 1.906 retry Rust pseudocode; not original or necessarily buildable source.
// Binary SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// Address: 0x1051fda88; symbol: __RNvMNtCsd3o7nXBhynO_6thread10transcriptNtB4_6Thread16transcript_items

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMNtCsd3o7nXBhynO_6thread10transcriptNtB4_6Thread16transcript_items(mut a0: *mut [u8; 16], mut a1: i64)
{
  let mut v1: u8; // tmp
  let mut v2: *mut u64; // stack - 0x135b0 | x21 | x24 | x8
  let mut v3: u32; // w27 | w8
  let mut v4: u8; // w27
  let mut v5: [u8; 16]; // q0 | stack - 0x3278 | stack - 0x66a8 | stack - 0x66b0
  let mut v6: bool; // tmp
  let mut v7: [u8; 408]; // stack - 0x13538
  let mut v8: [u8; 16]; // q0 | stack - 0x130e8
  let mut v9: [i64; 3]; // stack - 0x13398 | x9
  let mut v10: [u8; 8]; // stack - 0x64c0
  let mut v11: [u8; 8]; // stack - 0x133a0
  let mut v12: [*mut u8; 3]; // stack - 0xcb60 | x8
  let mut v13: [u8; 64]; // stack - 0x130a0
  let mut v14: u64; // stack - 0x32a0 | x9
  let mut v15: [u32; 6]; // stack - 0xcb48 | w8
  let mut v16: [u8; 17]; // stack - 0x71
  let mut v17: [u64; 16]; // stack - 0x66a0
  let mut v18: [u8; 24]; // stack - 0x64f0
  let mut v19: [u8; 128]; // stack - 0x6620
  let mut v20: [u8; 160]; // stack - 0x65a0
  let mut v21: u64; // d0 | stack - 0x130b8 | x8
  let mut v22: [u64; 29]; // stack - 0x67c0
  let mut v23: [u8; 16]; // stack - 0x6500
  let mut v24: [u8; 8]; // stack - 0x64d8
  let mut v25: [u8; 128]; // stack - 0x9910
  let mut v26: [u8; 128]; // stack - 0xcb30
  let mut v27: [i64; 14]; // stack - 0xcab0
  let mut v28: [u64; 1511]; // stack - 0xc848
  let mut v29: [i64; 77]; // stack - 0x9890
  let mut v30: [u64; 1485]; // stack - 0x9628
  let mut v31: i32; // w0 | w8
  let mut v32: *mut u64; // x0 | x22 | x8
  let mut v33: u64; // x1 | x26
  let mut v34: *mut i64; // x0 | x21 | x8
  let mut v35: *mut u8; // stack - 0x130c8 | stack - 0x13540 | stack - 0x13598 | x0 | x12 | x26 | x8 | x9
  let mut v36: u64; // stack - 0x13540 | x1 | x8
  let mut v37: u64; // stack - 0x13548 | x2 | x8
  let mut v38: u64; // stack - 0x13558 | x0 | x8
  let mut v39: *mut u8; // q0 | x24 | x8
  let mut v40: *mut u64; // x25 | x8
  let mut v41: u64; // stack - 0x130a8 | stack - 0x130c0 | x1 | x20 | x25 | x9
  let mut v42: u64; // x24 | x8 | x9
  let mut v43: u64; // stack - 0x13590 | x1 | x10 | x21 | x26 | x9
  let mut v44: i64; // stack - 0x13590 | tmp_ldxn | x0 | x10 | x21 | x8
  let mut v45: u64; // x11 | x24
  let mut v46: *mut [u8; 16]; // stack - 0x18 | x19
  let mut v47: i64; // stack - 0x130d0 | stack - 0x13548 | stack - 0x13550 | x19 | x20 | x8 | x9
  let mut v48: *mut u8; // stack - 0x30 | x22
  let mut v49: *mut u8; // stack - 0x130c8 | stack - 0x13540 | stack - 0x13580 | x0 | x10 | x13 | x14 | x24 | x26 | x9
  let mut v50: u64; // stack - 0x130a8 | stack - 0x13590 | x1 | x10 | x21 | x24 | x25 | x26 | x27 | x8 | x9
  let mut v51: *mut *mut u8; // stack - 0x60 | x28
  let mut v52: u64; // d0 | q0
  let mut v53: u64; // d1 | q0
  let mut v54: *mut u8; // d1
  let mut v55: u64; // d1 | q1
  let mut v56: [u8; 16]; // q1 | x1:x0
  let mut v57: *mut u8; // q1
  let mut v58: u64; // q1
  let mut v59: u64; // d2
  let mut v60: [u8; 16]; // q2 | x1:x0
  let mut v61: u64; // q2
  let mut v62: u64; // q3
  let mut v63: [u8; 16]; // q0 | ram 0x107d60d70 | stack - 0x13570 | x1:x0
  let mut v64: *mut u8; // stack - 0x130c8 | stack - 0x13580 | stack - 0x135d0 | x0 | x10 | x13 | x14 | x21 | x24 | x8 | x9
  let mut v65: *mut u8; // stack - 0x135b8 | stack - 0x135c8 | x8 | x9
  let mut v66: u8; // stack - 0x135bc
  let mut v67: *mut u8; // stack - 0x135b8 | x8 | x9
  let mut v68: *mut [u8; 16]; // stack - 0x13588 | x19 | x21 | x8
  let mut v69: *mut u8; // stack - 0x130c8 | stack - 0x13580 | x0 | x10 | x13 | x14 | x24 | x9
  let mut v70: *mut i64; // stack - 0x13380 | stack - 0x3298 | x8
  let mut v71: u64; // stack - 0x13350
  let mut v72: u64; // stack - 0x130d8 | x8
  let mut v73: i64; // stack - 0x130d0 | stack - 0x13548 | x8
  let mut v74: *mut u8; // stack - 0x130c8 | stack - 0x13540 | x0 | x10 | x26 | x9
  let mut v75: u64; // stack - 0x130c0 | x1 | x8
  let mut v76: i64; // q0 | stack - 0x130b0 | x8
  let mut v77: u64; // stack - 0x130a8 | x1 | x20 | x24 | x27 | x8
  let mut v78: u64; // stack - 0x13060
  let mut v79: u64; // stack - 0xcc18
  let mut v80: *mut u8; // stack - 0xca40 | x20
  let mut v81: u64; // d1 | stack - 0x66d8
  let mut v82: *mut i64; // q1 | stack - 0x66d0
  let mut v83: *mut u8; // d0 | stack - 0x66c8
  let mut v84: u64; // q0 | stack - 0x66c0
  let mut v85: u64; // d2 | stack - 0x66b8
  let mut v86: u64; // q2 | stack - 0x66b0
  let mut v87: u64; // stack - 0x66a8 | x8
  let mut v88: [u8; 16]; // q0 | stack - 0x64d0
  let mut v89: *mut u8; // d0 | stack - 0x64b8
  let mut v90: *mut u8; // q0 | stack - 0x64b0
  let mut v91: [u8; 16]; // q0 | stack - 0x64a8
  let mut v92: *mut i64; // d0 | stack - 0x13380 | stack - 0x3298 | stack - 0x66d0 | x8
  let mut v93: *mut u8; // q0 | stack - 0x3290 | stack - 0x66c8 | x10
  let mut v94: u64; // d1 | stack - 0x3288 | stack - 0x66c0
  let mut v95: u64; // q1 | stack - 0x3280 | stack - 0x66b8
  let mut v96: u64; // d0 | stack - 0x3220
  let mut v97: u64; // q0 | stack - 0x3218
  let mut v98: u64; // d0 | stack - 0x3210
  let mut v99: u64; // q0 | stack - 0x3208
  let mut v100: u64; // d0 | stack - 0x3200
  let mut v101: u64; // q0 | stack - 0x31f8
  let mut v102: u64; // d0 | stack - 0x31f0
  let mut v103: u64; // q0 | stack - 0x31e8
  let mut v104: u64; // d0 | stack - 0x31e0
  let mut v105: u64; // q0 | stack - 0x31d8
  let mut v106: u64; // d0 | stack - 0x31d0
  let mut v107: u64; // q0 | stack - 0x31c8
  let mut v108: u64; // d0 | stack - 0x31c0
  let mut v109: u64; // q0 | stack - 0x31b8
  let mut v110: u64; // d0 | stack - 0x31b0
  let mut v111: u64; // q0 | stack - 0x31a8
  
  v78 = 0;
  v64 = core::ptr::null_mut__;
  v47 = *((a1 + 0x13f0) as *mut i64);
  if *((v47 + 0x10) as *mut i64) != 0 {
    /* kuna: unstructured goto to label_1051febb8 */ panic!("kuna: unstructured goto to label_1051febb8");
  }
  *((v47 + 0x10) as *mut u64) = 0xffffffffffffffff;
  v46 = v7 as *mut [u8; 16];
  __RNvMs_NtCsd3o7nXBhynO_6thread16transcript_indexNtB4_15TranscriptIndex4sync(v7,v47 + 0x18);
  *((v47 + 0x10) as *mut i64) = *((v47 + 0x10) as *mut i64) + 1;
  __RNvMsB_NtCs3D23YHuNlAj_7deltadb6clientNtB5_14BufferSnapshot15slice_to_string(v8,v7,0,__RNvMsB_NtCs3D23YHuNlAj_7deltadb6clientNtB5_14BufferSnapshot3len(v7));
  v73 = 0;
  v74 = 0x8 as *mut u8;
  v75 = 0;
  v68 = a0; // branch-flip
  if v9[0] != 0 {
    if v70 != core::ptr::null_mut__ {
      __RNvNtCs8Mbv00yxnRz_4core9panicking9panic_fmt(0x1090e660f,0x5b,0x1098a5d68);
      /* kuna: unstructured goto to label_1051fec14 */ panic!("kuna: unstructured goto to label_1051fec14");
    }
    v14 = 0;
    v70 = v9;
  }
  else {
    v14 = 1;
    if v70 == core::ptr::null_mut__ {
      v14 = 2;
    }
  }
  v46 = v10 as *mut [u8; 16];
  v94 &= 0xffffffff00000000;
  v93 = v11;
  v51 = v12;
  v48 = v13;
  v92 = v70;
  __RNvMsp_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_11BTreeCursorINtNtNtCs3D23YHuNlAj_7deltadb6client3map15OrderedMapEntryNtNtB1a_13buffer_anchor12BufferAnchorNtNtCsd3o7nXBhynO_6thread15message_segment14MessageSegmentNtNtB2D_16transcript_index17TranscriptSummaryEuNtNtB7_9allocator11RcAllocatorE13seek_to_startB2D_(&mut v14);
  memcpy(v12,&mut v14,0x120);
  v80 = v7;
  while  {
    ((v15[0] != 0 && (v34 = *((v15 as i64 + (v15[0] as u64 * 2 + -1) * 8) as *mut *mut i64), *v34 == 1)) && (v41 = *((v15 as i64 + v15[0] as u64 * 2 * 8) as *mut u64), v41 < *(&mut v34[2] as *mut u32)))
  } {
    __RNvMsp_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_11BTreeCursorINtNtNtCs3D23YHuNlAj_7deltadb6client3map15OrderedMapEntryNtNtB1a_13buffer_anchor12BufferAnchorNtNtCsd3o7nXBhynO_6thread15message_segment14MessageSegmentNtNtB2D_16transcript_index17TranscriptSummaryEuNtNtB7_9allocator11RcAllocatorE4nextB2D_(v12);
    v31 = __RNvMsB_NtCs3D23YHuNlAj_7deltadb6clientNtB5_14BufferSnapshot17anchor_is_visible(v80,&mut v34[v41 * 0xfe + 0xea]);
    if v31 != 0 {
      v47 = 0xf;
      if 0xf <= (v34[v41 * 0xfe + 4] as u64) {
        v47 = v34[v41 * 0xfe + 4] - 0xf;
      }
      (*((*((v47 + 0x1090f073c) as *mut u8) as u64 * 4 + 0x1051fdbbc) as *mut *const ()))(); // jump-as-call
      return;
    }
  }
  v12[0] = v16;
  v35 = v74;
  v41 = v75;
  if 2 <= v75 {
    /* kuna: unstructured goto to label_1051febc4 */ panic!("kuna: unstructured goto to label_1051febc4");
  }
// label_1051fde38:
  loop {
    v21 = 0;
    v76 = 8;
    v77 = 0;
    v69 = v74;
    v35 = &mut v74[v75 * 0x18];
    __RNvMsB_NtCs3D23YHuNlAj_7deltadb6clientNtB5_14BufferSnapshot10end_anchor(v12,v7);
    __RNvMs8_NtCsd3o7nXBhynO_6thread16transcript_indexNtB5_14ThreadSnapshot21transcript_boundaries(v13,v7);
    v39 = v51[9];
    v54 = v51[10];
    v57 = v51[0xb];
    *(&mut v48[0x6500] as *mut *mut u8) = v51[8];
    *(&mut v48[0x6508] as *mut *mut u8) = v39;
    *(&mut v48[0x6510] as *mut *mut u8) = v54;
    *(&mut v48[0x6518] as *mut *mut u8) = v57;
    v39 = v51[0xd];
    v54 = v51[0xe];
    v57 = v51[0xf];
    *(&mut v48[0x6520] as *mut *mut u8) = v51[0xc];
    *(&mut v48[0x6528] as *mut *mut u8) = v39;
    *(&mut v48[0x6530] as *mut *mut u8) = v54;
    *(&mut v48[0x6538] as *mut *mut u8) = v57;
    v39 = v51[1];
    v54 = v51[2];
    v57 = v51[3];
    *(&mut v48[0x64c0] as *mut *mut u8) = *v51;
    *(&mut v48[0x64c8] as *mut *mut u8) = v39;
    *(&mut v48[0x64d0] as *mut *mut u8) = v54;
    *(&mut v48[0x64d8] as *mut *mut u8) = v57;
    v39 = v51[5];
    v54 = v51[6];
    v57 = v51[7];
    *(&mut v48[0x64e0] as *mut *mut u8) = v51[4];
    *(&mut v48[0x64e8] as *mut *mut u8) = v39;
    v79 = 0xfffffffffffffffe;
    *(&mut v48[0x64f0] as *mut *mut u8) = v54;
    *(&mut v48[0x64f8] as *mut *mut u8) = v57;
    memcpy(v12,v13,0x6540);
    v63 = dat_107d60d70;
    v6 = 0;
// label_1051fdf6c:
    v48 = v51[0xc91];
    v51[0xc91] = 0xfffffffffffffffe as *mut u8;
    if v48 == 0xfffffffffffffffe as *mut u8 {
      __RNCINvMs8_NtCsd3o7nXBhynO_6thread16transcript_indexNtB8_14ThreadSnapshot44effective_transcript_boundaries_from_cursorsNtB8_10SeekPrefixE0Ba_(&mut v14,v12);
      v48 = *(v46[0x322] as *mut *mut u8);
      if v48 == 0xffffffffffffffff as *mut u8 {
        /* kuna: unstructured goto to label_1051fe8e0 */ panic!("kuna: unstructured goto to label_1051fe8e0");
      }
// label_1051fdfc8:
      v47 = *(&mut v46[0x322][8] as *mut i64);
      v36 = *(v46[0x323] as *mut u64);
      v37 = *(&mut v46[0x323][8] as *mut u64);
      v38 = *(v46[0x324] as *mut u64);
      v40 = *(&mut v46[0x324][8] as *mut *mut u64);
      v39 = v51[0xc91];
      if v39 == 0xfffffffffffffffe as *mut u8 {
        __RNCINvMs8_NtCsd3o7nXBhynO_6thread16transcript_indexNtB8_14ThreadSnapshot44effective_transcript_boundaries_from_cursorsNtB8_10SeekPrefixE0Ba_(&mut v14,v12);
        v87 = *(v46[0x325] as *mut u64);
        v83 = *(v46[0x323] as *mut *mut u8);
        v84 = *(&mut v46[0x323][8] as *mut u64);
        v85 = *(v46[0x324] as *mut u64);
        v86 = *(&mut v46[0x324][8] as *mut u64);
        v81 = *(v46[0x322] as *mut u64);
        v82 = *(&mut v46[0x322][8] as *mut *mut i64);
        v39 = v51[0xc91];
      }
      v2 = v17;
      if v39 != 0xffffffffffffffff as *mut u8 {
        v2 = v51[0xc96] as *mut u64;
      }
      v104 = v2[8];
      v105 = v2[9];
      v106 = v2[10];
      v107 = v2[0xb];
      v108 = v2[0xc];
      v109 = v2[0xd];
      v110 = v2[0xe];
      v111 = v2[0xf];
      v96 = *v2;
      v97 = v2[1];
      v98 = v2[2];
      v99 = v2[3];
      v100 = v2[4];
      v101 = v2[5];
      v102 = v2[6];
      v103 = v2[7];
      v52 = *v40;
      v53 = v40[1];
      v55 = v40[2];
      v58 = v40[3];
      v59 = v40[4];
      v61 = v40[5];
      v62 = v40[7];
      *(v46[0x325] as *mut u64) = v40[6];
      *(&mut v46[0x325][8] as *mut u64) = v62;
      *(v46[0x324] as *mut u64) = v59;
      *(&mut v46[0x324][8] as *mut u64) = v61;
      *(v46[0x323] as *mut u64) = v55;
      *(&mut v46[0x323][8] as *mut u64) = v58;
      *(v46[0x322] as *mut u64) = v52;
      *(&mut v46[0x322][8] as *mut u64) = v53;
      v52 = v40[8];
      v53 = v40[9];
      v56 = *(&mut v40[10] as *mut [u8; 16]);
      v60 = *(&mut v40[0xc] as *mut [u8; 16]);
      v46[0x329] = *(&mut v40[0xe] as *mut [u8; 16]);
      v46[0x328] = v60;
      v46[0x327] = v56;
      *(v46[0x326] as *mut u64) = v52;
      *(&mut v46[0x326][8] as *mut u64) = v53;
      v39 = *(&mut v46[0x32e][8] as *mut *mut u8);
      v51[0xcc0] = *(v46[0x32e] as *mut *mut u8);
      v51[0xcc1] = v39;
      v39 = *(&mut v46[0x32f][8] as *mut *mut u8);
      v51[0xcc2] = *(v46[0x32f] as *mut *mut u8);
      v51[0xcc3] = v39;
      v39 = *(&mut v46[0x330][8] as *mut *mut u8);
      v51[0xcc4] = *(v46[0x330] as *mut *mut u8);
      v51[0xcc5] = v39;
      v39 = *(&mut v46[0x331][8] as *mut *mut u8);
      v51[0xcc6] = *(v46[0x331] as *mut *mut u8);
      v51[0xcc7] = v39;
      v39 = *(&mut v46[0x32a][8] as *mut *mut u8);
      v51[0xcb8] = *(v46[0x32a] as *mut *mut u8);
      v51[0xcb9] = v39;
      v39 = *(&mut v46[0x32b][8] as *mut *mut u8);
      v51[0xcba] = *(v46[0x32b] as *mut *mut u8);
      v51[0xcbb] = v39;
      v39 = *(&mut v46[0x32c][8] as *mut *mut u8);
      v51[0xcbc] = *(v46[0x32c] as *mut *mut u8);
      v51[0xcbd] = v39;
      v39 = *(&mut v46[0x32d][8] as *mut *mut u8);
      v51[0xcbe] = *(v46[0x32d] as *mut *mut u8);
      v51[0xcbf] = v39;
      v39 = *(&mut v46[0x326][8] as *mut *mut u8);
      v51[0xcb0] = *(v46[0x326] as *mut *mut u8);
      v51[0xcb1] = v39;
      v39 = *(&mut v46[0x327][8] as *mut *mut u8);
      v51[0xcb2] = *(v46[0x327] as *mut *mut u8);
      v51[0xcb3] = v39;
      v39 = *(&mut v46[0x328][8] as *mut *mut u8);
      v51[0xcb4] = *(v46[0x328] as *mut *mut u8);
      v51[0xcb5] = v39;
      v39 = *(&mut v46[0x329][8] as *mut *mut u8);
      v51[0xcb6] = *(v46[0x329] as *mut *mut u8);
      v51[0xcb7] = v39;
      v39 = *(&mut v46[0x322][8] as *mut *mut u8);
      v51[0xca8] = *(v46[0x322] as *mut *mut u8);
      v51[0xca9] = v39;
      v39 = *(&mut v46[0x323][8] as *mut *mut u8);
      v51[0xcaa] = *(v46[0x323] as *mut *mut u8);
      v51[0xcab] = v39;
      v39 = *(&mut v46[0x324][8] as *mut *mut u8);
      v51[0xcac] = *(v46[0x324] as *mut *mut u8);
      v51[0xcad] = v39;
      *(&mut v51[0xcae] as *mut [u8; 16]) = v46[0x325];
      v56 = __RNvMsB_NtCs3D23YHuNlAj_7deltadb6clientNtB5_14BufferSnapshot14resolve_anchor(v7,v19);
      v41 = SUB168(v56,8);
      v60 = __RNvMsB_NtCs3D23YHuNlAj_7deltadb6clientNtB5_14BufferSnapshot14resolve_anchor(v7,v20);
      v33 = SUB168(v60,8);
      if (SUB168(v56,0) != 1 || (SUB168(v60,0) & 1 == 0)) {
        /* kuna: unstructured goto to label_1051fe1b0 */ panic!("kuna: unstructured goto to label_1051fe1b0");
      }
      if (0x3 as *mut u8) <= v48 {
        v1 = &mut v48[-4] as u8 + 0x7;
        if (0x5 as *mut u8) <= &mut v48[-4] {
          v1 = 0x6;
        }
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
        v32 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x10,8) as *mut u64;
        if v32 != core::ptr::null_mut__ {
          v50 = v77;
          *v32 = v41;
          v32[1] = v33;
          if v77 == v21 {
            __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map12HashMapEntryINtNtB7_4sync3ArceENtNtCsd3o7nXBhynO_6thread10attachment16ThreadAttachmentEE8grow_oneB2d_(&mut v21);
          }
          v40 = (v76 + v50 * 0x60) as *mut u64;
          *v40 = 1;
          v40[1] = v32 as u64;
          *(&mut v40[2] as *mut [u8; 16]) = v63;
          v40[6] = 0xffffffffffffffff;
          v40[9] = v41;
          v40[10] = v33;
          *(&mut v40[0xb] as *mut u8) = v1;
          v77 = v50 + 1;
          /* kuna: unstructured goto to label_1051fdf6c */ panic!("kuna: unstructured goto to label_1051fdf6c");
        }
        /* kuna: unstructured goto to label_1051febac */ panic!("kuna: unstructured goto to label_1051febac");
      }
      if v48 != core::ptr::null_mut__ {
        if v48 != 0x1 as *mut u8 {
          /* kuna: unstructured goto to label_1051fe748 */ panic!("kuna: unstructured goto to label_1051fe748");
        }
        __RNvMsa_NtCsd3o7nXBhynO_6thread16transcript_indexNtB5_14ThreadSnapshot22source_boundary_cursor(&mut v14,v7,v19);
        if *(v46[0x322] as *mut i64) != -1 {
          memcpy(v10,&mut v14,0x3220);
          v3 = *(&mut v46[1][8] as *mut u32);
          v50 = v3 as u64;
          if v3 != 0 {
            v34 = v22[v3 as u64 * 100 + 1] as *mut i64;
            if (*v34 != 1 || ((*(&mut v34[2] as *mut u32) as u64) <= v22[v3 as u64 * 100])) {
              v34 = core::ptr::null_mut__;
            }
            else {
              v34 = &mut v34[v22[v3 as u64 * 100] * 0xfe + 4];
            }
            v39 = v10;
            loop {
              if v39[0x30] != 0xff {
                (**((*(&mut v39[0xb0] as *mut i64) + 0x20) as *mut *mut *const ()))(*(&mut v39[200] as *mut u64),*(&mut v39[0xb8] as *mut u64),*(&mut v39[0xc0] as *mut u64));
              }
              if *(&mut v39[0x318] as *mut u64) != 0xffffffffffffffff && 2 <= *(&mut v39[0x318] as *mut u64) {
                (**((*(&mut v39[800] as *mut i64) + 0x20) as *mut *mut *const ()))(*(&mut v39[0x338] as *mut u64),*(&mut v39[0x328] as *mut u64),*(&mut v39[0x330] as *mut u64));
              }
              v39 = &mut v39[800];
              v50 -= 1;
              if !(v50 != 0) {
                break;
              }
            }
            if v34 == core::ptr::null_mut__ {
              v66 = 1;
              /* kuna: unstructured goto to label_1051fe640 */ panic!("kuna: unstructured goto to label_1051fe640");
            }
            if (*v34 != 0x10 || (*(&mut v34[0x52] as *mut u8) == 0x2)) {
              /* kuna: unstructured goto to label_1051fe354 */ panic!("kuna: unstructured goto to label_1051fe354");
            }
            v44 = __RINvMsk_NtCs2EvyNBZUBuT_17delta_collections12cow_hash_mapINtB6_10CowHashMapNtNtCs3D23YHuNlAj_7deltadb5delta7ActorIdNtNtCsd3o7nXBhynO_6thread15message_segment18AgentActorMetadataNtNtB8_9allocator12ArcAllocatorE3getB1b_EB1T_(v71,&mut v34[0x52]);
            if v44 != 0 { // branch-flip
              __RNvMs0_NtCsd3o7nXBhynO_6thread15message_segmentNtB5_18AgentActorMetadata8identity(&mut v14,v44);
              v67 = *(v46[0x322] as *mut *mut u8);
              if v67 != 0xffffffffffffffff as *mut u8 {
                v52 = *(&mut v46[0x322][8] as *mut u64);
                v53 = *(v46[0x323] as *mut u64);
                v55 = *(&mut v46[0x323][8] as *mut u64);
                *(*v46 as *mut u64) = *(v46[0x322] as *mut u64);
                *(&mut (*v46)[8] as *mut u64) = v52;
                *(v46[1] as *mut u64) = v53;
                *(&mut v46[1][8] as *mut u64) = v55;
                v46[2] = v46[0x324];
                v46[3] = v46[0x325];
                *(v46[4] as *mut u64) = *(v46[0x326] as *mut u64);
                if *(*v46 as *mut i64) != 0 { // branch-flip
                  v67 = 0xffffffffffffffff as *mut u8;
                }
                else {
                  v51[0xccc] = v89;
                  v51[0xccd] = v90;
                  *(&mut v51[0xcce] as *mut [u8; 16]) = v91._0_16_;
                  v51[0xcd1] = core::ptr::null_mut__;
                  v51[0xcd2] = 0x1 as *mut u8;
                  v51[0xcd3] = core::ptr::null_mut__;
                  *(v46[0x322] as *mut *mut u8) = v23;
                  *(&mut v46[0x322][8] as *mut *mut *const ()) = __RNvXsV_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArceENtNtCs8Mbv00yxnRz_4core3fmt7Display3fmtCsd3o7nXBhynO_6thread;
                  *(v46[0x323] as *mut *mut u8) = v18;
                  *(&mut v46[0x323][8] as *mut *mut *const ()) = __RNvXsV_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArceENtNtCs8Mbv00yxnRz_4core3fmt7Display3fmtCsd3o7nXBhynO_6thread;
                  if __RNvNtCs8Mbv00yxnRz_4core3fmt5write(v24,0x1098ade98,0x10940661d,&mut v14) != 0 {
                    /* kuna: unstructured goto to label_1051fec14 */ panic!("kuna: unstructured goto to label_1051fec14");
                  }
                  v67 = v51[0xcd1];
                  *(&mut v51[0xcc8] as *mut [u8; 16]) = v88._0_16_;
                  v44 = *(v51[0xccc] as *mut i64);
                  *(v51[0xccc] as *mut i64) = v44 + -1;
                  LORelease();
                  if v44 != 1 { // branch-flip
                    v44 = *(v51[0xcce] as *mut i64);
                    *(v51[0xcce] as *mut i64) = v44 + -1;
                    LORelease();
                    if v44 == 1 {
                      /* kuna: unstructured goto to label_1051fe8c0 */ panic!("kuna: unstructured goto to label_1051fe8c0");
                    }
// label_1051fe888:
                    v44 = *(*v46 as *mut i64);
                  }
                  else {
                    DataMemoryBarrier(2,1);
                    __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcShE9drop_slowCs4AvsSZ4hCRs_14regex_automata(v23);
                    v44 = *(v51[0xcce] as *mut i64);
                    *(v51[0xcce] as *mut i64) = v44 + -1;
                    LORelease();
                    if v44 != 1 {
                      /* kuna: unstructured goto to label_1051fe888 */ panic!("kuna: unstructured goto to label_1051fe888");
                    }
// label_1051fe8c0:
                    DataMemoryBarrier(2,1);
                    __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcShE9drop_slowCs4AvsSZ4hCRs_14regex_automata(v18);
                    v44 = *(*v46 as *mut i64);
                  }
                  if v44 == 0 {
                    /* kuna: unstructured goto to label_1051fe89c */ panic!("kuna: unstructured goto to label_1051fe89c");
                  }
                }
                __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsd3o7nXBhynO_6thread7harness13AgentIdentityEBF_(v10);
              }
            }
            else {
              v67 = 0xffffffffffffffff as *mut u8;
            }
// label_1051fe89c:
            v66 = 1;
            v65 = 0xffffffffffffffff as *mut u8;
            /* kuna: unstructured goto to label_1051fe42c */ panic!("kuna: unstructured goto to label_1051fe42c");
          }
        }
// label_1051fe354:
        v66 = 1;
// label_1051fe420:
        v65 = 0xffffffffffffffff as *mut u8;
// label_1051fe424:
        v67 = v65;
        /* kuna: unstructured goto to label_1051fe42c */ panic!("kuna: unstructured goto to label_1051fe42c");
      }
      __RNvMsa_NtCsd3o7nXBhynO_6thread16transcript_indexNtB5_14ThreadSnapshot22source_boundary_cursor(&mut v14,v7,v19);
      v65 = *(v46[0x322] as *mut *mut u8);
      if v65 == 0xffffffffffffffff as *mut u8 {
// label_1051fe414:
        v66 = 0;
        /* kuna: unstructured goto to label_1051fe424 */ panic!("kuna: unstructured goto to label_1051fe424");
      }
      memcpy(v10,&mut v14,0x3220);
      v3 = *(&mut v46[1][8] as *mut u32);
      v50 = v3 as u64;
      if v3 == 0 {
// label_1051fe41c:
        v66 = 0;
        /* kuna: unstructured goto to label_1051fe420 */ panic!("kuna: unstructured goto to label_1051fe420");
      }
      v34 = v22[v3 as u64 * 100 + 1] as *mut i64;
      if (*v34 != 1 || ((*(&mut v34[2] as *mut u32) as u64) <= v22[v3 as u64 * 100])) {
        v34 = core::ptr::null_mut__;
      }
      else {
        v34 = &mut v34[v22[v3 as u64 * 100] * 0xfe + 4];
      }
      v39 = v10;
      loop {
        if v39[0x30] != 0xff {
          (**((*(&mut v39[0xb0] as *mut i64) + 0x20) as *mut *mut *const ()))(*(&mut v39[200] as *mut u64),*(&mut v39[0xb8] as *mut u64),*(&mut v39[0xc0] as *mut u64));
        }
        if *(&mut v39[0x318] as *mut u64) != 0xffffffffffffffff && 2 <= *(&mut v39[0x318] as *mut u64) {
          (**((*(&mut v39[800] as *mut i64) + 0x20) as *mut *mut *const ()))(*(&mut v39[0x338] as *mut u64),*(&mut v39[0x328] as *mut u64),*(&mut v39[0x330] as *mut u64));
        }
        v39 = &mut v39[800];
        v50 -= 1;
        if !(v50 != 0) {
          break;
        }
      }
      if v34 != core::ptr::null_mut__ { // branch-flip
        if *v34 != 0xf {
          /* kuna: unstructured goto to label_1051fe41c */ panic!("kuna: unstructured goto to label_1051fe41c");
        }
        v65 = v34[3] as *mut u8;
        if v65 == 0xffffffffffffffff as *mut u8 {
          /* kuna: unstructured goto to label_1051fe414 */ panic!("kuna: unstructured goto to label_1051fe414");
        }
        __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v14,&mut v34[3]);
        v66 = 0;
        v65 = *(v46[0x322] as *mut *mut u8);
        v51[0xcca] = v92 as *mut u8;
        v51[0xccb] = v93;
        v67 = 0xffffffffffffffff as *mut u8;
      }
      else {
        v66 = 0;
// label_1051fe640:
        v67 = 0xffffffffffffffff as *mut u8;
        v65 = 0xffffffffffffffff as *mut u8;
      }
// label_1051fe42c:
      __RNvMs9_NtCsd3o7nXBhynO_6thread16transcript_indexNtB5_14ThreadSnapshot28source_message_content_range(&mut v14,v7,v19,0);
      v31 = *(v46[0x322] as *mut i32);
      v43 = *(&mut v46[0x322][8] as *mut u64);
      v42 = *(v46[0x323] as *mut u64);
      *(*v46 as *mut u64) = 0;
      *(&mut (*v46)[8] as *mut u64) = 8;
      *(v46[1] as *mut u64) = 0;
      v50 = v41;
      if v41 <= v43 {
        v50 = v43;
      }
      if v31 == 0 {
        v50 = v41;
      }
      v43 = v33;
      if v6 {
        if v64 != core::ptr::null_mut__ {
          v45 = *(&mut v64[0x10] as *mut u64);
          v49 = v69;
          /* kuna: unstructured goto to label_1051fe4c0 */ panic!("kuna: unstructured goto to label_1051fe4c0");
        }
// label_1051fe5e4:
        v44 = 0;
        v64 = core::ptr::null_mut__;
        if v42 <= v33 {
          v43 = v42;
        }
        if v31 == 0 {
          v43 = v33;
        }
      }
      else {
        if v69 == v35 {
          /* kuna: unstructured goto to label_1051fe5e4 */ panic!("kuna: unstructured goto to label_1051fe5e4");
        }
        v45 = *(&mut v69[0x10] as *mut u64);
        v49 = &mut v69[0x18];
        v64 = v69;
// label_1051fe4c0:
        if v45 <= v50 {
          loop {
            v69 = v49;
            if v69 == v35 {
              /* kuna: unstructured goto to label_1051fe5e4 */ panic!("kuna: unstructured goto to label_1051fe5e4");
            }
            v49 = &mut v69[0x18];
            if !(*(&mut v69[0x10] as *mut u64) <= v50) {
              break;
            }
          }
          v64 = v69;
        }
        v69 = v49;
        if v42 <= v33 {
          v43 = v42;
        }
        if v31 == 0 {
          v43 = v33;
        }
        v42 = *(&mut v64[8] as *mut u64);
        if v43 <= v42 { // branch-flip
          v44 = 0;
        }
        else {
          if v42 <= v50 { // branch-flip
            v44 = 0;
            v42 = *(&mut v64[0x10] as *mut u64);
            v50 = v43;
            if v42 <= v43 {
              v50 = v42;
            }
          }
          else {
            __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtNtCs8Mbv00yxnRz_4core3ops5range5RangejEE8grow_oneCs4Xl2xw3ZkfK_11zeta_prompt(v10);
            v32 = *(&mut (*v46)[8] as *mut *mut u64);
            *v32 = v50;
            v32[1] = v42;
            *(v46[1] as *mut u64) = 1;
            v44 = 1;
            v42 = *(&mut v64[0x10] as *mut u64);
            v50 = v43;
            if v42 <= v43 {
              v50 = v42;
            }
          }
          if v69 != v35 { // branch-flip
            v64 = v69;
            loop {
              v69 = &mut v64[0x18];
              v45 = *(&mut v64[8] as *mut u64);
              if v43 <= v45 {
                /* kuna: unstructured goto to label_1051fe65c */ panic!("kuna: unstructured goto to label_1051fe65c");
              }
              if v42 < v45 {
                if v44 == *(*v46 as *mut i64) {
                  __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtNtCs8Mbv00yxnRz_4core3ops5range5RangejEE8grow_oneCs4Xl2xw3ZkfK_11zeta_prompt(v10);
                }
                v32 = (*(&mut (*v46)[8] as *mut i64) + v44 * 0x10) as *mut u64;
                *v32 = v50;
                v32[1] = v45;
                v44 += 1;
                *(v46[1] as *mut i64) = v44;
              }
              v42 = *(&mut v64[0x10] as *mut u64);
              v50 = v43;
              if v42 <= v43 {
                v50 = v42;
              }
              v64 = v69;
              if !(v69 != v35) {
                break;
              }
            }
            v64 = core::ptr::null_mut__;
          }
          else {
            v64 = core::ptr::null_mut__;
          }
        }
      }
// label_1051fe65c:
      if v50 < v43 {
        if v44 == *(*v46 as *mut i64) {
          __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtNtCs8Mbv00yxnRz_4core3ops5range5RangejEE8grow_oneCs4Xl2xw3ZkfK_11zeta_prompt(v10);
        }
        v32 = (*(&mut (*v46)[8] as *mut i64) + v44 * 0x10) as *mut u64;
        *v32 = v50;
        v32[1] = v43;
        *(v46[1] as *mut i64) = v44 + 1;
      }
      v50 = v77;
      v46[0x322] = *v46;
      *(v46[0x323] as *mut u64) = *(v46[1] as *mut u64);
      if v77 == v21 {
        __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map12HashMapEntryINtNtB7_4sync3ArceENtNtCsd3o7nXBhynO_6thread10attachment16ThreadAttachmentEE8grow_oneB2d_(&mut v21);
      }
      v52 = *(&mut v46[0x322][8] as *mut u64);
      v40 = (v76 + v50 * 0x60) as *mut u64;
      *v40 = *(v46[0x322] as *mut u64);
      v40[1] = v52;
      v40[2] = *(v46[0x323] as *mut u64);
      v40[3] = v65 as u64;
      v39 = v51[0xccb];
      v40[4] = v51[0xcca] as u64;
      v40[5] = v39 as u64;
      v40[6] = v67 as u64;
      *(&mut v40[7] as *mut [u8; 16]) = *(&mut v51[0xcc8] as *mut [u8; 16]);
      v40[9] = v41;
      v40[10] = v33;
      *(&mut v40[0xb] as *mut u8) = v66;
      v77 = v50 + 1;
      v6 = 1;
      if v48 != 0x2 as *mut u8 {
        /* kuna: unstructured goto to label_1051fdf6c */ panic!("kuna: unstructured goto to label_1051fdf6c");
      }
      /* kuna: unstructured goto to label_1051fe748 */ panic!("kuna: unstructured goto to label_1051fe748");
    }
    *(v46[0x322] as *mut *mut u8) = v48;
    v92 = v82;
    v93 = v83;
    v94 = v84;
    v95 = v85;
    v5._8_8_ = v87;
    v5._0_8_ = v86;
    if v48 != 0xffffffffffffffff as *mut u8 {
      /* kuna: unstructured goto to label_1051fdfc8 */ panic!("kuna: unstructured goto to label_1051fdfc8");
    }
// label_1051fe8e0:
    v3 = *(&mut v51[3] as *mut u32);
    if v3 != 0 {
      v47 = 0;
      *(&mut v51[3] as *mut u32) = 0;
      loop {
        if v26[v47] != 0xff {
          (**((*((v27 as i64 + v47) as *mut i64) + 0x20) as *mut *mut *const ()))(*((v27 as i64 + v47 + 0x18) as *mut u64),*((v27 as i64 + v47 + 8) as *mut u64),*((v27 as i64 + v47 + 0x10) as *mut u64));
        }
        if *((v28 as i64 + v47) as *mut u64) != 0xffffffffffffffff && 2 <= *((v28 as i64 + v47) as *mut u64) {
          (**((*((v28 as i64 + v47 + 8) as *mut i64) + 0x20) as *mut *mut *const ()))(*((v28 as i64 + v47 + 0x20) as *mut u64),*((v28 as i64 + v47 + 0x10) as *mut u64),*((v28 as i64 + v47 + 0x18) as *mut u64));
        }
        v47 += 800;
        if !(v3 as u64 * 800 - v47 != 0) {
          break;
        }
      }
    }
    if v51[0xc88] != 0xffffffffffffffff as *mut u8 && 2 <= v51[0xc88] { // branch-flip
      (**(&mut v51[0xc89][0x20] as *mut *mut *const ()))(v51[0xc8c],v51[0xc8a],v51[0xc8b]);
      v3 = *(&mut v51[0x647] as *mut u32);
    }
    else {
      v3 = *(&mut v51[0x647] as *mut u32);
    }
    if v3 != 0 {
      v47 = 0;
      *(&mut v51[0x647] as *mut u32) = 0;
      loop {
        if v25[v47] != 0xff {
          (**((*((v29 as i64 + v47) as *mut i64) + 0x20) as *mut *mut *const ()))(*((v29 as i64 + v47 + 0x18) as *mut u64),*((v29 as i64 + v47 + 8) as *mut u64),*((v29 as i64 + v47 + 0x10) as *mut u64));
        }
        if *((v30 as i64 + v47) as *mut u64) != 0xffffffffffffffff && 2 <= *((v30 as i64 + v47) as *mut u64) {
          (**((*((v30 as i64 + v47 + 8) as *mut i64) + 0x20) as *mut *mut *const ()))(*((v30 as i64 + v47 + 0x20) as *mut u64),*((v30 as i64 + v47 + 0x10) as *mut u64),*((v30 as i64 + v47 + 0x18) as *mut u64));
        }
        v47 += 800;
        if !(v3 as u64 * 800 - v47 != 0) {
          break;
        }
      }
    }
    v47 = v73;
    v35 = v74;
    if v51[0xc91] == 0x2 as *mut u8 {
      (**(&mut v51[0xc92][0x20] as *mut *mut *const ()))(v51[0xc95],v51[0xc93],v51[0xc94]);
      v47 = v73;
      v35 = v74;
    }
    v73 = v47;
    v74 = v35;
    if v75 == 0 {
      /* kuna: unstructured goto to label_1051feb20 */ panic!("kuna: unstructured goto to label_1051feb20");
    }
    v48 = &mut v35[v75 * 0x18];
    v49 = v35;
    loop {
      v4 = *v49;
      if v4 == 0xff {
        /* kuna: unstructured goto to label_1051feb20 */ panic!("kuna: unstructured goto to label_1051feb20");
      }
      if v4 & 0xfe != 8 {
        break;
      }
// label_1051fea94:
      v49 = &mut v49[0x18];
      if v49 == v48 {
// label_1051feb20:
        if v47 != 0 {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v35,v47 * 0x18,8);
        }
        v12[0] = v16;
        if 2 <= v77 {
          if 0x15 <= v77 { // branch-flip
            __RINvNtNtNtCs8Mbv00yxnRz_4core5slice4sort6stable14driftsort_mainNtNtCsd3o7nXBhynO_6thread10transcript14TranscriptItemNCINvMNtCshxvaOLs88l5_5alloc5sliceSBZ_11sort_by_keyjNCNvMB11_NtB13_6Thread16transcript_itemss4_0E0INtNtB1Y_3vec3VecBZ_EEB13_(v76,v77,v12);
          }
          else {
            __RINvNtNtNtNtCs8Mbv00yxnRz_4core5slice4sort6shared9smallsort25insertion_sort_shift_leftNtNtCsd3o7nXBhynO_6thread10transcript14TranscriptItemNCINvMNtCshxvaOLs88l5_5alloc5sliceSB1m_11sort_by_keyjNCNvMB1o_NtB1q_6Thread16transcript_itemss4_0E0EB1q_(v76,v77,1,v12);
          }
        }
        *(&mut v68[1][8] as *mut u64) = v21;
        *(v68[2] as *mut i64) = v76;
        *(&mut v68[2][8] as *mut u64) = v77;
        *v68 = v8._0_16_;
        *(v68[1] as *mut u64) = v72;
        __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsd3o7nXBhynO_6thread16transcript_index14ThreadSnapshotEBF_(v7);
        return;
      }
    }
    v51 = *(&mut v49[8] as *mut *mut *mut u8);
    v46 = *(&mut v49[0x10] as *mut *mut [u8; 16]);
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v34 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x10,8) as *mut i64;
    if v34 != core::ptr::null_mut__ {
      v41 = v77;
      *v34 = v51 as i64;
      v34[1] = v46 as i64;
      if v77 == v21 {
        __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map12HashMapEntryINtNtB7_4sync3ArceENtNtCsd3o7nXBhynO_6thread10attachment16ThreadAttachmentEE8grow_oneB2d_(&mut v21);
      }
      v40 = (v76 + v41 * 0x60) as *mut u64;
      *v40 = 1;
      v40[1] = v34 as u64;
      *(&mut v40[2] as *mut [u8; 16]) = v63;
      v40[6] = 0xffffffffffffffff;
      v40[9] = v51 as u64;
      v40[10] = v46 as u64;
      *(&mut v40[0xb] as *mut u8) = v4;
      v77 = v41 + 1;
      /* kuna: unstructured goto to label_1051fea94 */ panic!("kuna: unstructured goto to label_1051fea94");
    }
// label_1051febac:
    __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x10);
// label_1051febb8:
    v63 = __RNvNtCs8Mbv00yxnRz_4core4cell22panic_already_borrowed(0x1098ad738);
    v41 = SUB168(v63,8);
    v35 = SUB168(v63,0);
// label_1051febc4:
    if 0x15 <= v41 {
      /* kuna: unstructured goto to label_1051fec38 */ panic!("kuna: unstructured goto to label_1051fec38");
    }
    __RINvNtNtNtNtCs8Mbv00yxnRz_4core5slice4sort6shared9smallsort25insertion_sort_shift_leftTNtNtCsd3o7nXBhynO_6thread10transcript18TranscriptItemKindINtNtNtBa_3ops5range5RangejEENCINvMNtCshxvaOLs88l5_5alloc5sliceSB1m_11sort_by_keyjNCNvMB1p_NtB1r_6Thread16transcript_itemss0_0E0EB1r_(v35,v41,1,v12);
  }
// label_1051fe1b0:
  if v48 != 0x2 as *mut u8 {
    /* kuna: unstructured goto to label_1051fdf6c */ panic!("kuna: unstructured goto to label_1051fdf6c");
  }
// label_1051fe748:
  (**((v47 + 0x20) as *mut *mut *const ()))(v38,v36,v37);
  /* kuna: unstructured goto to label_1051fdf6c */ panic!("kuna: unstructured goto to label_1051fdf6c");
// label_1051fec14:
  v63 = __RNvNtCs8Mbv00yxnRz_4core6result13unwrap_failed(_a_Display_implementation_returned_an_error_unexpectedlyRepositoryDeltaVersionErrorDiffAnchorkey__InsertionIdis_basePointrowcolumnSaved_location_keys_must_contain_12_or_32_bytes_,0x37,v16,0x1098ad3b8,0x1098adec8);
  v41 = SUB168(v63,8);
  v35 = SUB168(v63,0);
// label_1051fec38:
  __RINvNtNtNtCs8Mbv00yxnRz_4core5slice4sort6stable14driftsort_mainTNtNtCsd3o7nXBhynO_6thread10transcript18TranscriptItemKindINtNtNtB8_3ops5range5RangejEENCINvMNtCshxvaOLs88l5_5alloc5sliceSBZ_11sort_by_keyjNCNvMB12_NtB14_6Thread16transcript_itemss0_0E0INtNtB2w_3vec3VecBZ_EEB14_(v35,v41,v12);
  /* kuna: unstructured goto to label_1051fde38 */ panic!("kuna: unstructured goto to label_1051fde38");
}