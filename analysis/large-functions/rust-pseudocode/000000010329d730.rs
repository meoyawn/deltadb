// Kuna 1.906 unsafe Rust pseudocode, not original or necessarily buildable source.
// Binary SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// Address: 0x10329d730
// Symbol: __RNvNtCsjRfj4QlNGuc_5tools17diff_highlighting12capture_runs
// Demangled: tools::diff_highlighting::capture_runs

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvNtCsjRfj4QlNGuc_5tools17diff_highlighting12capture_runs(mut a0: *mut [u8; 16], mut a1: *mut i64, mut a2: *mut i64, mut a3: *mut (), mut a4: u64, mut a5: i64) // return-dupe
{
  let mut v1: *mut [u8; 16]; // stack - 0x2e0 | x22 | x27
  let mut v2: *mut i32; // x10
  let mut v3: *mut *mut i64; // x19 | x8
  let mut v4: *mut u8; // stack - 0x2f8 | x9
  let mut v5: u32; // w8
  let mut v6: [u8; 16]; // d1 | q0 | q1 | stack - 0x128 | stack - 0x238 | stack - 0x240
  let mut v7: [u8; 16]; // d1 | q1 | stack - 0x128 | stack - 0x130 | stack - 0x288 | stack - 0x290
  let mut v8: [u8; 16]; // q0 | stack - 0x128 | stack - 0x130
  let mut v9: [u8; 16]; // q0 | stack - 0x128 | stack - 0x130
  let mut v10: [u8; 16]; // q0 | stack - 0x128 | stack - 0x130 | stack - 0x170
  let mut v11: [u8; 16]; // q0 | stack - 0x11c | stack - 0x120 | stack - 0x128 | stack - 0x238 | stack - 0x90 | x1
  let mut v12: [u8; 16]; // q0 | stack - 0x118 | stack - 0x230 | stack - 0x280
  let mut v13: [u8; 16]; // q1 | stack - 0x108 | stack - 0x120 | x1:x0
  let mut v14: [u8; 16]; // stack - 0x1a8
  let mut v15: [u8; 16]; // stack - 0x178
  let mut v16: u64; // stack - 0x110 | stack - 0x360 | x11 | x21 | x8
  let mut v17: u64; // stack - 0xe8 | x26
  let mut v18: [u8; 8]; // d0 | q0 | q3 | stack - 0x130 | stack - 0x140 | stack - 0x150 | stack - 0x358 | x0 | x12 | x22 | x8
  let mut v19: u64; // stack - 0x150 | stack - 0x2d8 | x8
  let mut v20: *mut [u8; 16]; // stack - 0x2d0 | stack - 0x2f0 | x1 | x19 | x26 | x27 | x28 | x8 | x9
  let mut v21: *mut [u8; 16]; // stack - 0x2c8 | stack - 0x2e8 | x2 | x20 | x21 | x28 | x8 | x9
  let mut v22: *mut [u8; 16]; // d0 | stack - 0x148 | stack - 0x260 | stack - 0x330 | x8 | x9
  let mut v23: u64; // stack - 0x2a8 | x0
  let mut v24: i64; // stack - 0x2b0 | stack - 0x328 | x10 | x21 | x22 | x4 | x8 | x9
  let mut v25: *mut i64; // stack - 0x268 | x8
  let mut v26: [u8; 16]; // q0 | stack - 0x1c0 | x8 | x9
  let mut v27: u64; // d0 | stack - 0x150 | stack - 0x190 | x8 | x9
  let mut v28: *mut i64; // stack - 0x2c0 | stack - 0x338 | x1 | x21
  let mut v29: *mut [u8; 16]; // d0 | stack - 0x148 | stack - 0xb0 | x8
  let mut v30: u64; // stack - 0x348 | stack - 0xc8 | x8
  let mut v31: *mut [u8; 16]; // d0 | q0 | stack - 0x148 | stack - 0x188 | stack - 0x258 | stack - 0x260 | stack - 0xb0 | x21 | x8 | x9
  let mut v32: [u8; 17]; // stack - 0x71
  let mut v33: i64; // stack - 0x1d8 | x8
  let mut v34: i64; // stack - 0x1c8 | stack - 0x308 | tmp_ldxn | x10 | x11 | x19 | x20 | x21 | x22 | x8
  let mut v35: *mut [u8; 16]; // stack - 0x148 | stack - 0x188 | stack - 0x210 | stack - 0x2c8 | stack - 0x2d0 | stack - 0x310 | stack - 0x328 | stack - 0xc0 | x0 | x10 | x13 | x19 | x20 | x21 | x22 | x24 | x28 | x8 | x9
  let mut v36: u64; // stack - 0x300 | x0 | x19 | x28 | x3
  let mut v37: [u8; 8]; // stack - 0x150 | stack - 0x308 | stack - 0x358 | x0 | x10 | x11 | x12 | x8 | x9
  let mut v38: *mut [u8; 16]; // stack - 0x2d0 | stack - 0x2e0 | stack - 0x2f0 | x0 | x1 | x19 | x20 | x21 | x22 | x26 | x27 | x8 | x9
  let mut v39: *mut [u8; 16]; // stack - 0x148 | stack - 0x188 | stack - 0x2c8 | stack - 0x2d0 | stack - 0x2e8 | stack - 0x2f8 | stack - 0x328 | stack - 0xc0 | x0 | x10 | x19 | x2 | x20 | x21 | x22 | x24 | x28 | x8 | x9
  let mut v40: *mut [u8; 16]; // stack - 0x148 | stack - 0x2c8 | stack - 0x2e0 | stack - 0x318 | x0 | x1 | x20 | x21 | x24 | x28 | x8 | x9
  let mut v41: *mut u64; // x20 | x8 | x9
  let mut v42: *mut [u8; 16]; // stack - 0x188 | stack - 0x2c8 | stack - 0x2d0 | stack - 0x2e0 | stack - 0x2e8 | stack - 0x2f0 | stack - 0x2f8 | stack - 0x328 | stack - 0xc0 | x0 | x1 | x10 | x19 | x20 | x22 | x23 | x24 | x26 | x27 | x28 | x8 | x9
  let mut v43: *mut [u8; 16]; // stack - 0x260 | stack - 0x2e0 | x1 | x20 | x22 | x25 | x27 | x8 | x9
  let mut v44: *mut u64; // x9
  let mut v45: u64; // stack - 0x130 | stack - 0x2e8 | stack - 0xb8 | x0 | x1 | x10 | x19 | x20 | x23 | x9
  let mut v46: *mut i64; // x19
  let mut v47: *mut *mut [u8; 16]; // x19
  let mut v48: i64; // stack - 0x2e0 | stack - 0xf8 | x1 | x19 | x20 | x21 | x25 | x8
  let mut v49: bool; // w22
  let mut v50: [u8; 8]; // stack - 0x150 | stack - 0x358 | x0 | x12 | x22 | x8
  let mut v51: *mut [u8; 16]; // x23
  let mut v52: u64; // stack - 0x180 | stack - 0x300 | stack - 0xb8 | x1 | x19 | x20 | x23 | x24 | x25 | x28 | x3 | x8
  let mut v53: *mut [u8; 16]; // stack - 0x2d0 | stack - 0x2f0 | x1 | x26 | x27
  let mut v54: *mut [u8; 16]; // stack - 0x2c8 | stack - 0x2d0 | stack - 0x2f0 | x1 | x19 | x21 | x26 | x27 | x28 | x8 | x9
  let mut v55: i64; // x1 | x20 | x22 | x27
  let mut v56: u64; // x28
  let mut v57: *mut (); // stack - 0x350 | x2 | x8
  let mut v58: u64; // stack - 0x190 | stack - 0x348 | stack - 0xc8 | x8 | x9
  let mut v59: i64; // stack - 0x340 | x20 | x21
  let mut v60: *mut i64; // stack - 0x2c0 | stack - 0x338 | x1 | x21
  let mut v61: *mut [u8; 16]; // stack - 0x260 | stack - 0x330 | x8 | x9
  let mut v62: *mut [u8; 16]; // stack - 0x318 | x20 | x21 | x8
  let mut v63: u64; // stack - 0x300 | x19 | x3
  let mut v64: *mut [u8; 16]; // stack - 0x2d0 | stack - 0x2f0 | x1 | x26 | x27 | x8 | x9
  let mut v65: *mut u64; // stack - 0x2b8 | x8
  let mut v66: *mut [u8; 16]; // d0 | stack - 0x140 | stack - 0x250 | stack - 0x2a0
  let mut v67: u64; // q0 | stack - 0x138 | stack - 0x248 | stack - 0x298
  let mut v68: *mut [u8; 16]; // d2 | q0 | stack - 0x140 | stack - 0x148 | stack - 0x258 | x10 | x21 | x8
  let mut v69: [u8; 16]; // d0 | q0 | q1 | stack - 0x130 | stack - 0x138 | stack - 0x140 | stack - 0x248 | stack - 0x250 | stack - 0x298
  let mut v70: u64; // d1 | q1 | stack - 0x128 | stack - 0x130 | stack - 0x240 | stack - 0x290
  let mut v71: u64; // q1 | stack - 0x128 | stack - 0x238 | stack - 0x288
  let mut v72: u64; // stack - 0x230
  let mut v73: u64; // stack - 0x118 | stack - 0x228
  let mut v74: *mut [u8; 16]; // stack - 0x220 | x9
  let mut v75: i64; // stack - 0x218 | x10
  let mut v76: *mut [u8; 16]; // d0 | stack - 0x148 | stack - 0x210 | stack - 0x310 | x13 | x21 | x8
  let mut v77: i64; // q0 | stack - 0x208 | x8
  let mut v78: u64; // d1 | stack - 0x200 | x1
  let mut v79: u64; // q1 | stack - 0x1f8
  let mut v80: u64; // d2 | stack - 0x1f0
  let mut v81: u64; // q2 | stack - 0x1e8
  let mut v82: u64; // stack - 0x1e0 | x0 | x8
  let mut v83: i64; // stack - 0x1d0 | x8
  let mut v84: i64; // stack - 0x1c8 | x20 | x22 | x8
  let mut v85: [u8; 16]; // q1 | stack - 0x1b0 | x8
  let mut v86: u64; // stack - 0x1a0 | x8
  let mut v87: *mut [u8; 16]; // q0 | stack - 0x148 | stack - 0x188 | x22 | x9
  let mut v88: [u8; 16]; // q1 | stack - 0x138 | stack - 0x140 | stack - 0x180 | x23 | x24
  let mut v89: u64; // stack - 0x120 | stack - 0x160 | x8
  let mut v90: *mut [u8; 16]; // d0 | q0 | stack - 0x140 | stack - 0x250 | stack - 0x258 | stack - 0x2a0 | stack - 0xa8 | x1
  let mut v91: u64; // q0 | stack - 0x138 | stack - 0x248 | stack - 0x298
  let mut v92: u64; // d1 | stack - 0x130 | stack - 0x240 | stack - 0x290 | x19
  let mut v93: u64; // d1 | q1 | stack - 0x128 | stack - 0x238 | stack - 0x240 | stack - 0x288 | x1
  let mut v94: u32; // stack - 0x120
  let mut v95: u32; // stack - 0x11c
  let mut v96: u64; // stack - 0x118 | stack - 0x228 | stack - 0x80 | x8
  let mut v97: [u8; 16]; // q4 | stack - 0x110 | stack - 0x218 | stack - 0x360 | x11 | x21 | x8
  let mut v98: *mut [u8; 16]; // d0 | stack - 0x100 | stack - 0x210
  let mut v99: i64; // q0 | stack - 0x208 | stack - 0xf8 | x20 | x8
  let mut v100: u64; // d1 | stack - 0x200 | stack - 0xf0 | x1 | x8
  let mut v101: u64; // q1 | stack - 0x1f8 | stack - 0xe8 | x26
  let mut v102: u64; // d2 | stack - 0x1f0 | stack - 0xe0
  let mut v103: u64; // q2 | stack - 0x1e8 | stack - 0xd8
  let mut v104: u64; // stack - 0x1e0 | stack - 0xd0 | x0 | x8
  let mut v105: *mut [u8; 16]; // stack - 0xc0 | x0 | x22 | x8 | x9
  let mut v106: u64; // stack - 0xb8 | x1 | x20 | x23 | x24 | x8
  let mut v107: *mut [u8; 16]; // q0 | stack - 0x140 | stack - 0xa8 | x1
  let mut v108: [u8; 16]; // d1 | q1 | stack - 0x130 | stack - 0x138 | stack - 0x240 | stack - 0xa0
  let mut v109: u64; // stack - 0x118 | stack - 0x228 | stack - 0x80 | x8 | x9
  
  v54 = v53;
  if a4 == 0 {
    /* kuna: unstructured goto to label_10329e79c */ panic!("kuna: unstructured goto to label_10329e79c");
  }
  v54 = *((a3 as i64 + 8) as *mut *mut [u8; 16]);
  v39 = *((a3 as i64 + a4 * 0x28 + -0x18) as *mut *mut [u8; 16]);
  v5 = *((*a2 + 0x20) as *mut u32);
  v94 = 0;
  v18._0_16_ = ZEXT816(0);
  v91 = 0;
  v90 = core::ptr::null_mut__;
  v93 = 0;
  v92 = 0;
  if v5 != 0 { // branch-flip
    v34 = v5 as u64 * 0x38;
    v48 = *a2 + 0x28;
    loop {
      v55 = v48 + 0x38;
      __RNvXsn_NtCs3D23YHuNlAj_7deltadb4ropeNtB5_12ChunkSummaryNtNtCs2EvyNBZUBuT_17delta_collections5btree7Summary10add_assign(v18,v48,1);
      v34 -= 0x38;
      v48 = v55;
      if !(v34 != 0) {
        break;
      }
    }
    v19 = v18._0_8_;
  }
  else {
    v19 = 0;
  }
  v61 = a1[1] as *mut [u8; 16];
  v59 = a1[2];
  v65 = &mut v19;
  v62 = a0; // branch-flip
  v57 = a3;
  v60 = a2;
  v63 = a4;
  v20 = v54;
  v21 = v39;
  v28 = a2;
  v24 = a5;
  if v54 <= v39 && v39 as i64 - v54 as i64 != 0 {
    if (a5 != 0 && (__RNvMs_NtCscs23McpvJh7_8language6syntaxNtB4_22SyntaxCancellationFlag12is_cancelled(a5) & 1 != 0)) {
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v35 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x40,8) as *mut [u8; 16];
      if v35 != core::ptr::null_mut__ {
        *(*v35 as *mut i64) = v39 as i64 - v54 as i64;
        *(&mut (*v35)[8] as *mut u64) = 0xffffffffffffffff;
        v52 = 1;
        v58 = 1;
        /* kuna: unstructured goto to label_10329e1f4 */ panic!("kuna: unstructured goto to label_10329e1f4");
      }
      /* kuna: unstructured goto to label_10329e758 */ panic!("kuna: unstructured goto to label_10329e758");
    }
    v23 = __RNvMsz_Csj9kP1hwAPBv_11tree_sitterNtB5_11QueryCursor3new();
    v68 = (v61 as i64 + v59 * 0x28) as *mut [u8; 16];
    v69._8_8_ = &mut v21 as u64;
    v69._0_8_ = &mut v20 as u64;
    v13._8_8_ = 0;
    v13._0_8_ = v97._8_8_;
    v97._0_16_ = v13._0_16_ << 0x40;
    v22 = v61;
    __RINvXsw_CsbBzRLphz2l6_8smallvecINtB6_8SmallVecATRNtNtCscs23McpvJh7_8language6syntax14HighlightLayerRNtNtCs43gzWtAWN6D_13language_core7grammar16HighlightsConfigEj4_EINtNtNtNtCs8Mbv00yxnRz_4core4iter6traits7collect6ExtendBJ_E6extendINtNtNtB2J_8adapters10filter_map9FilterMapINtNtNtB2L_5slice4iter4IterBL_ENCINvBN_19collect_layer_spansNtNtCs8Xwf1g8Uyxg_8tools_ui12capture_name11CaptureNameINtNtB3L_3map3MapINtNtCs3D23YHuNlAj_7deltadb4rope15RopeSliceChunksNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorENCNCNvNtCsjRfj4QlNGuc_5tools17diff_highlighting12capture_runs00ENCB8k_0NvMB5m_B5k_9from_nameE0EEB8o_(v18,&mut v22);
    v50 = v18._0_8_;
    v40 = v31;
    v7._8_8_ = v93;
    v7._0_8_ = v92;
    v66 = v90;
    v67 = v91;
    v12._8_8_ = v96;
    v12._0_8_ = CONCAT44(v95,v94);
    v16 = v97._0_8_;
    v35 = v31;
    if (v97._0_8_ as u64) <= (0x4 as *mut [u8; 16]) {
      v35 = v97._0_8_ as *mut [u8; 16];
    }
    if v35 == core::ptr::null_mut__ {
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v35 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x40,8) as *mut [u8; 16];
      if v35 != core::ptr::null_mut__ {
        *(*v35 as *mut i64) = v21 as i64 - v20 as i64;
        *(&mut (*v35)[8] as *mut u64) = 0xffffffffffffffff;
        v52 = 1;
        v58 = 1;
        /* kuna: unstructured goto to label_10329d99c */ panic!("kuna: unstructured goto to label_10329d99c");
      }
      /* kuna: unstructured goto to label_10329e758 */ panic!("kuna: unstructured goto to label_10329e758");
    }
    if v35 == 0x1 as *mut [u8; 16] {
      v35 = v31;
      if (0x5 as *mut [u8; 16]) <= (v97._0_8_ as u64) {
        v35 = (v18._0_8_ as *mut *mut [u8; 16])[1];
      }
      v42 = *(v35[2] as *mut *mut [u8; 16]);
      v51 = *((v35[2] as i64 + 8) as *mut *mut [u8; 16]);
      __RNvMsz_Csj9kP1hwAPBv_11tree_sitterNtB5_11QueryCursor14set_byte_range(&mut v23,v54,v39);
      v25 = &mut v24;
      v3 = core::ptr::null_mut__;
      if a5 != 0 {
        v3 = &mut v25;
      }
      if 5 <= (v16 as u64) { // branch-flip
        v40 = *(&mut (v50 as *mut u8)[8] as *mut *mut [u8; 16]);
        v37 = *(v50 as *mut *mut [u8; 16]) as [u8; 8];
      }
      else {
        v37 = v50;
      }
      __RNvMse_Csj9kP1hwAPBv_11tree_sitterNtB5_4Tree9root_node(v18,v37);
      __RINvMsz_Csj9kP1hwAPBv_11tree_sitterNtB6_11QueryCursor21captures_with_optionsNCINvNtCscs23McpvJh7_8language6syntax19collect_layer_spansNtNtCs8Xwf1g8Uyxg_8tools_ui12capture_name11CaptureNameINtNtNtNtCs8Mbv00yxnRz_4core4iter8adapters3map3MapINtNtCs3D23YHuNlAj_7deltadb4rope15RopeSliceChunksNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorENCNCNvNtCsjRfj4QlNGuc_5tools17diff_highlighting12capture_runs00ENCB5F_0NvMB2a_B28_9from_nameEs_0RShEB5J_(&mut v22,&mut v23,(v40[1] as i64 + 8) as *mut *mut [u8; 16],v18,&mut v28,v3,0x109692698);
      v39 = v20;
      v33 = 0;
      v83 = 8;
      v84 = 0;
      v30 = 0;
      v105 = 0x8 as *mut [u8; 16];
      v106 = 0;
      __RNvXsE_Csj9kP1hwAPBv_11tree_sitterINtB5_13QueryCapturesNCINvNtCscs23McpvJh7_8language6syntax19collect_layer_spansNtNtCs8Xwf1g8Uyxg_8tools_ui12capture_name11CaptureNameINtNtNtNtCs8Mbv00yxnRz_4core4iter8adapters3map3MapINtNtCs3D23YHuNlAj_7deltadb4rope15RopeSliceChunksNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorENCNCNvNtCsjRfj4QlNGuc_5tools17diff_highlighting12capture_runs00ENCB5k_0NvMB1P_B1N_9from_nameEs_0RShENtCsbdKDZmjLdGj_18streaming_iterator17StreamingIterator7advanceB5o_(&mut v22);
      while v77 != 0 {
        if v78 <= v82 {
          /* kuna: unstructured goto to label_10329e790 */ panic!("kuna: unstructured goto to label_10329e790");
        }
        v35 = (v77 + v82 * 0x28) as *mut [u8; 16];
        v26._0_16_ = *v35;
        v85._0_16_ = v35[1];
        v86 = *(v35[2] as *mut u64);
        v13._0_16_ = __RNvMsi_Csj9kP1hwAPBv_11tree_sitterNtB5_4Node10byte_range(v26);
        v40 = SUB168(v13._0_16_,8);
        v35 = SUB168(v13._0_16_,0);
        if (v35 < v40 && (v20 < v40)) {
          if v21 <= v35 {
            break;
          }
          v38 = (v86 & 0xffffffff) as *mut [u8; 16];
          if v51 <= v38 {
            /* kuna: unstructured goto to label_10329e7b0 */ panic!("kuna: unstructured goto to label_10329e7b0");
          }
          __RNvMNtCs8Xwf1g8Uyxg_8tools_ui12capture_nameNtB2_11CaptureName9from_name(v18,*(v42[v38 as i64] as *mut u64),*(&mut v42[v38 as i64][8] as *mut u64));
          if v18._0_8_ != 0xffffffffffffffff {
            v88._8_8_ = v91;
            v88._0_8_ = v90 as u64;
            v27 = v18._0_8_ as u64;
            v87 = v31;
            v10._8_8_ = v93;
            v10._0_8_ = v92;
            v89 = CONCAT44(v95,v94);
            v38 = v20;
            if v20 <= v35 {
              v38 = v35;
            }
            if v39 < v38 {
              v48 = v83 + -0x40;
              v34 = v84;
              v35 = v39;
              loop {
                if v34 != 0 {
                  v43 = (v48 + v34 * 0x40) as *mut [u8; 16];
                  loop {
                    v39 = *(*v43 as *mut *mut [u8; 16]);
                    if v35 < v39 {
                      if v38 <= v39 {
                        v39 = v38;
                      }
                      __RNvXsF_NtCs8Xwf1g8Uyxg_8tools_ui12capture_nameNtB5_11CaptureNameNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v31,&mut (*v43)[8]);
                      /* kuna: unstructured goto to label_10329e6b0 */ panic!("kuna: unstructured goto to label_10329e6b0");
                    }
                    v34 -= 1;
                    v13._0_16_ = v43[3];
                    v18._0_16_ = *v43;
                    v93 = SUB168(v43[2],8);
                    v92 = SUB168(v43[2],0);
                    v96 = SUB168(v13._0_16_,8);
                    v95 = SUB164(v13._0_16_,4);
                    v94 = SUB164(v13._0_16_,0);
                    v91 = SUB168(v43[1],8);
                    v90 = SUB168(v43[1],0);
                    v84 = v34;
                    if v31 != 0xffffffffffffffff as *mut [u8; 16] {
                      __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCs8Xwf1g8Uyxg_8tools_ui12capture_name11CaptureNameECsjRfj4QlNGuc_5tools(&mut v31);
                    }
                    v43 = &mut v43[-4];
                    if !(v34 != 0) {
                      break;
                    }
                  }
                }
                v34 = 0;
                v31 = 0xffffffffffffffff as *mut [u8; 16];
                v39 = v38;
// label_10329e6b0:
                v52 = v106;
                v29 = v31;
                v107 = v90;
                v108._8_8_ = v92;
                v108._0_8_ = v91;
                v11._8_4_ = v94;
                v11._0_8_ = v93;
                v11._12_4_ = v95;
                v109 = v96;
                if v106 == v30 {
                  __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtNtCsbUEgOCc5a7I_12futures_util6stream15futures_ordered12OrderWrapperINtNtCs8Mbv00yxnRz_4core6result6ResultIB1Y_INtNtCs3D23YHuNlAj_7deltadb6client7ReplicaNtNtB2J_8worktree8WorktreeENtCs6SvTSpOxgPN_6anyhow5ErrorENtNtCsknDSj2gI8Pz_4gpui4util7TimeoutEEE8grow_oneCsjRfj4QlNGuc_5tools(&mut v30);
                }
                v43 = &mut v105[v52 * 4];
                *(&mut (*v43)[8] as *mut *mut [u8; 16]) = v29;
                *(v43[1] as *mut *mut [u8; 16]) = v107;
                *(*v43 as *mut i64) = v39 as i64 - v35 as i64;
                *(&mut v43[1][8] as *mut [u8; 16]) = v108._0_16_;
                *(&mut v43[2][8] as *mut [u8; 16]) = v11._0_16_;
                *(&mut v43[3][8] as *mut u64) = v109;
                v106 = v52 + 1;
                v35 = v39;
                if !(v39 < v38) {
                  break;
                }
              }
            }
            v34 = v84;
            if v40 <= v39 { // branch-flip
              __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCs8Xwf1g8Uyxg_8tools_ui12capture_name11CaptureNameECsjRfj4QlNGuc_5tools(&mut v27);
            }
            else {
              v31 = v87;
              v18._0_8_ = v27 as [u8; 8];
              v91 = SUB168(v88._0_16_,8);
              v90 = SUB168(v88._0_16_,0);
              v93 = SUB168(v10._0_16_,8);
              v92 = SUB168(v10._0_16_,0);
              v95 = ((v89 as u64) >> 0x20) as u32;
              v94 = v89 as u32;
              if v84 == v33 {
                __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtNtCsbUEgOCc5a7I_12futures_util6stream15futures_ordered12OrderWrapperINtNtCs8Mbv00yxnRz_4core6result6ResultIB1Y_INtNtCs3D23YHuNlAj_7deltadb6client7ReplicaNtNtB2J_8worktree8WorktreeENtCs6SvTSpOxgPN_6anyhow5ErrorENtNtCsknDSj2gI8Pz_4gpui4util7TimeoutEEE8grow_oneCsjRfj4QlNGuc_5tools(&mut v33);
              }
              v41 = (v83 + v34 * 0x40) as *mut u64;
              *v41 = v40 as u64;
              v41[1] = v18._0_8_;
              v41[2] = v31 as u64;
              v41[3] = v90 as u64;
              v41[4] = v91;
              v9._8_8_ = v93;
              v9._0_8_ = v92;
              *(&mut v41[5] as *mut [u8; 16]) = v9._0_16_;
              v41[7] = CONCAT44(v95,v94);
              v84 = v34 + 1;
            }
          }
        }
        __RNvXsE_Csj9kP1hwAPBv_11tree_sitterINtB5_13QueryCapturesNCINvNtCscs23McpvJh7_8language6syntax19collect_layer_spansNtNtCs8Xwf1g8Uyxg_8tools_ui12capture_name11CaptureNameINtNtNtNtCs8Mbv00yxnRz_4core4iter8adapters3map3MapINtNtCs3D23YHuNlAj_7deltadb4rope15RopeSliceChunksNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorENCNCNvNtCsjRfj4QlNGuc_5tools17diff_highlighting12capture_runs00ENCB5k_0NvMB1P_B1N_9from_nameEs_0RShENtCsbdKDZmjLdGj_18streaming_iterator17StreamingIterator7advanceB5o_(&mut v22);
      }
      v100 = v78;
      v101 = v79;
      v102 = v80;
      v103 = v81;
      v97._8_8_ = v75;
      v97._0_8_ = v74 as u64;
      v93 = v71;
      v92 = v70;
      v96 = v73;
      v95 = ((v72 as u64) >> 0x20) as u32;
      v94 = v72 as u32;
      v104 = v82;
      v98 = v76;
      v99 = v77;
      v31 = v68;
      v18._0_8_ = v22 as [u8; 8];
      v91 = SUB168(v69._0_16_,8);
      v90 = SUB168(v69._0_16_,0);
      if v90 != core::ptr::null_mut__ {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v91,v90,1);
      }
      if v93 != 0 {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(CONCAT44(v95,v94),v93,1);
      }
      if v18._0_8_ != 0 {
        __RNvXs4_Csj9kP1hwAPBv_11tree_sitterNtB5_22QueryCursorOptionsDropNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(v18 as u64 | 8);
      }
      if (a5 != 0 && (__RNvMs_NtCscs23McpvJh7_8language6syntaxNtB4_22SyntaxCancellationFlag12is_cancelled(v24) & 1 != 0)) {
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
        v35 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x40,8) as *mut [u8; 16];
        v53 = v54;
        if v35 == core::ptr::null_mut__ {
          /* kuna: unstructured goto to label_10329e758 */ panic!("kuna: unstructured goto to label_10329e758");
        }
        *(*v35 as *mut i64) = v21 as i64 - v20 as i64;
        *(&mut (*v35)[8] as *mut u64) = 0xffffffffffffffff;
        if v106 != 0 {
          v46 = &mut (*v105)[8] as *mut i64;
          v52 = v106;
          loop {
            if *v46 != -1 {
              __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCs8Xwf1g8Uyxg_8tools_ui12capture_name11CaptureNameECsjRfj4QlNGuc_5tools(v46);
            }
            v46 = &mut v46[8];
            v52 -= 1;
            if !(v52 != 0) {
              break;
            }
          }
        }
        if v30 != 0 {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v105,v30 << 6,8);
        }
        v52 = 1;
        v58 = 1;
        v34 = v84;
      }
      else {
        v35 = v21;
        if v21 <= v39 { // branch-flip
          v52 = v106;
          v58 = v30;
          v34 = v84;
          v35 = v105;
        }
        else {
          v48 = v83 + -0x40;
          v34 = v84;
          loop {
            if v34 != 0 {
              v40 = (v48 + v34 * 0x40) as *mut [u8; 16];
              loop {
                v42 = *(*v40 as *mut *mut [u8; 16]);
                if v39 < v42 {
                  if v35 <= v42 {
                    v42 = v35;
                  }
                  __RNvXsF_NtCs8Xwf1g8Uyxg_8tools_ui12capture_nameNtB5_11CaptureNameNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v31,&mut (*v40)[8]);
                  /* kuna: unstructured goto to label_10329e070 */ panic!("kuna: unstructured goto to label_10329e070");
                }
                v34 -= 1;
                v13._0_16_ = v40[3];
                v18._0_16_ = *v40;
                v93 = SUB168(v40[2],8);
                v92 = SUB168(v40[2],0);
                v96 = SUB168(v13._0_16_,8);
                v95 = SUB164(v13._0_16_,4);
                v94 = SUB164(v13._0_16_,0);
                v91 = SUB168(v40[1],8);
                v90 = SUB168(v40[1],0);
                v84 = v34;
                if v31 != 0xffffffffffffffff as *mut [u8; 16] {
                  __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCs8Xwf1g8Uyxg_8tools_ui12capture_name11CaptureNameECsjRfj4QlNGuc_5tools(&mut v31);
                }
                v40 = &mut v40[-4];
                if !(v34 != 0) {
                  break;
                }
              }
            }
            v34 = 0;
            v31 = 0xffffffffffffffff as *mut [u8; 16];
            v42 = v35;
// label_10329e070:
            v52 = v106;
            v29 = v31;
            v107 = v90;
            v108._8_8_ = v92;
            v108._0_8_ = v91;
            v11._8_4_ = v94;
            v11._0_8_ = v93;
            v11._12_4_ = v95;
            v109 = v96;
            if v106 == v30 {
              __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtNtCsbUEgOCc5a7I_12futures_util6stream15futures_ordered12OrderWrapperINtNtCs8Mbv00yxnRz_4core6result6ResultIB1Y_INtNtCs3D23YHuNlAj_7deltadb6client7ReplicaNtNtB2J_8worktree8WorktreeENtCs6SvTSpOxgPN_6anyhow5ErrorENtNtCsknDSj2gI8Pz_4gpui4util7TimeoutEEE8grow_oneCsjRfj4QlNGuc_5tools(&mut v30);
            }
            v40 = &mut v105[v52 * 4];
            *(&mut (*v40)[8] as *mut *mut [u8; 16]) = v29;
            *(v40[1] as *mut *mut [u8; 16]) = v107;
            *(*v40 as *mut i64) = v42 as i64 - v39 as i64;
            *(&mut v40[1][8] as *mut u64) = v108._0_8_;
            *(v40[2] as *mut u64) = v108._8_8_;
            *(&mut v40[2][8] as *mut [u8; 16]) = v11._0_16_;
            *(&mut v40[3][8] as *mut u64) = v109;
            v106 = v52 + 1;
            v39 = v42;
            if !(v42 < v35) {
              break;
            }
          }
          v52 = v106;
          v58 = v30;
          v34 = v84;
          v35 = v105;
        }
      }
      v84 = v34;
      if v34 != 0 {
        v48 = v83 + 8;
        loop {
          __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCs8Xwf1g8Uyxg_8tools_ui12capture_name11CaptureNameECsjRfj4QlNGuc_5tools(v48);
          v48 += 0x40;
          v34 -= 1;
          if !(v34 != 0) {
            break;
          }
        }
      }
      if v33 != 0 {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v83,v33 << 6,8);
      }
// label_10329d99c:
      if (0x5 as *mut [u8; 16]) <= (v16 as u64) {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v50,v16 << 4,8);
      }
// label_10329e1ec:
      __RNvXsN_Csj9kP1hwAPBv_11tree_sitterNtB5_11QueryCursorNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(&mut v23);
      /* kuna: unstructured goto to label_10329e1f4 */ panic!("kuna: unstructured goto to label_10329e1f4");
    }
    v30 = 0;
    v105 = 0x8 as *mut [u8; 16];
    v106 = 0;
    v69._8_8_ = v91;
    v69._0_8_ = v90 as u64;
    v70 = v92;
    v71 = v93;
    v73 = v96;
    v4 = core::ptr::null_mut__;
    if a5 != 0 {
      v4 = v26;
    }
    v74 = v97._0_8_ as *mut [u8; 16];
    if (v97._0_8_ as u64) <= (0x4 as *mut [u8; 16]) {
      v74 = core::ptr::null_mut__;
    }
    v68 = core::ptr::null_mut__;
    if (v97._0_8_ as u64) <= (0x4 as *mut [u8; 16]) {
      v68 = v31;
    }
    v22 = v18._0_8_ as *mut [u8; 16];
    v37 = v18._0_8_;
    if (v97._0_8_ as u64) <= (0x4 as *mut [u8; 16]) {
      v37 = &mut v22 as [u8; 8];
    }
    v40 = core::ptr::null_mut__;
    v72 = CONCAT44(v95,v94);
    v76 = v35;
    loop {
      v75 = *v40 as i64 + 1;
      v42 = (*v40 as i64 + 1) as *mut [u8; 16];
      v38 = *(*((v37 as i64 + v40 * 0x10) as *mut [u8; 16]) as *mut *mut [u8; 16]);
      v40 = *((*((v37 as i64 + v40 * 0x10) as *mut [u8; 16]) as i64 + 8) as *mut *mut [u8; 16]);
      v34 = *(v40[2] as *mut i64);
      v52 = *(&mut v40[2][8] as *mut u64);
      __RNvMsz_Csj9kP1hwAPBv_11tree_sitterNtB5_11QueryCursor14set_byte_range(&mut v23,v54,v39);
      v26._0_8_ = &mut v24 as u64;
      __RNvMse_Csj9kP1hwAPBv_11tree_sitterNtB5_4Tree9root_node(&mut v27,v38);
      __RINvMsz_Csj9kP1hwAPBv_11tree_sitterNtB6_11QueryCursor20matches_with_optionsNCINvNtCscs23McpvJh7_8language6syntax19collect_layer_spansNtNtCs8Xwf1g8Uyxg_8tools_ui12capture_name11CaptureNameINtNtNtNtCs8Mbv00yxnRz_4core4iter8adapters3map3MapINtNtCs3D23YHuNlAj_7deltadb4rope15RopeSliceChunksNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorENCNCNvNtCsjRfj4QlNGuc_5tools17diff_highlighting12capture_runs00ENCB5E_0NvMB29_B27_9from_nameEs2_0RShEB5I_(v18,&mut v23,&mut v40[1][8],&mut v27,&mut v28,v4,0x1096926f0);
      loop {
        v53 = &mut v22 as *mut [u8; 16];
        __RNvXsC_Csj9kP1hwAPBv_11tree_sitterINtB5_12QueryMatchesNCINvNtCscs23McpvJh7_8language6syntax19collect_layer_spansNtNtCs8Xwf1g8Uyxg_8tools_ui12capture_name11CaptureNameINtNtNtNtCs8Mbv00yxnRz_4core4iter8adapters3map3MapINtNtCs3D23YHuNlAj_7deltadb4rope15RopeSliceChunksNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorENCNCNvNtCsjRfj4QlNGuc_5tools17diff_highlighting12capture_runs00ENCB5j_0NvMB1O_B1M_9from_nameEs2_0RShENtCsbdKDZmjLdGj_18streaming_iterator17StreamingIterator7advanceB5n_(v18);
        v64 = v54;
        if v99 == 0 {
          break;
        }
        if v100 != 0 {
          v55 = v100 * 0x28;
          v48 = v99;
          loop {
            v53 = &mut v22 as *mut [u8; 16];
            v13._0_16_ = __RNvMsi_Csj9kP1hwAPBv_11tree_sitterNtB5_4Node10byte_range(v48);
            v43 = SUB168(v13._0_16_,8);
            v40 = SUB168(v13._0_16_,0);
            if (v40 < v43 && (v20 < v43 && v40 < v21)) {
              v45 = *((v48 + 0x20) as *mut u32) as u64;
              if v52 <= v45 {
                __RNvNtCs8Mbv00yxnRz_4core9panicking18panic_bounds_check(v45,v52,0x109692718);
                /* kuna: unstructured goto to label_10329e758 */ panic!("kuna: unstructured goto to label_10329e758");
              }
              v41 = (v34 + v45 * 0x10) as *mut u64;
              __RNvMNtCs8Xwf1g8Uyxg_8tools_ui12capture_nameNtB2_11CaptureName9from_name(&mut v29,*v41,v41[1]);
              if v29 != 0xffffffffffffffff as *mut [u8; 16] {
                v45 = v106;
                v17 = v101;
                v56 = *(v38[1] as *mut u64);
                if v106 == v30 {
                  __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecNtNtCsd3o7nXBhynO_6thread9subagents22SelectiveWorktreeMergeE8grow_oneCsjRfj4QlNGuc_5tools(&mut v30);
                }
                v41 = (v105 as i64 + v45 * 0x58) as *mut u64;
                *v41 = v56;
                v41[1] = v40 as u64;
                v41[2] = v43 as u64;
                v41[3] = v17;
                v41[4] = v29 as u64;
                v41[5] = v107 as u64;
                v41[6] = v108._0_8_;
                v41[7] = v108._8_8_;
                *(&mut v41[8] as *mut [u8; 16]) = v11._0_16_;
                v41[10] = v109;
                v106 = v45 + 1;
              }
            }
            v48 += 0x28;
            v55 -= 0x28;
            if !(v55 != 0) {
              break;
            }
          }
        }
      }
      if v90 != core::ptr::null_mut__ {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v91,v90,1);
      }
      if v93 != 0 {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(CONCAT44(v95,v94),v93,1);
      }
      if v18._0_8_ != 0 {
        __RNvXs4_Csj9kP1hwAPBv_11tree_sitterNtB5_22QueryCursorOptionsDropNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(&mut v31);
      }
      v40 = v42;
      if !(v42 != v35) {
        break;
      }
    }
    if (0x5 as *mut [u8; 16]) <= (v16 as u64) {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v50,v16 << 4,8);
    }
    if (a5 != 0 && (__RNvMs_NtCscs23McpvJh7_8language6syntaxNtB4_22SyntaxCancellationFlag12is_cancelled(v24) & 1 != 0)) {
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v35 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x40,8) as *mut [u8; 16];
      if v35 != core::ptr::null_mut__ {
        *(*v35 as *mut i64) = v21 as i64 - v20 as i64;
        *(&mut (*v35)[8] as *mut u64) = 0xffffffffffffffff;
        if v106 != 0 {
          v39 = &mut v105[2];
          v52 = v106;
          loop {
            __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCs8Xwf1g8Uyxg_8tools_ui12capture_name11CaptureNameECsjRfj4QlNGuc_5tools(v39);
            v39 = &mut v39[5][8] as *mut [u8; 16];
            v52 -= 1;
            if !(v52 != 0) {
              break;
            }
          }
        }
        if v30 != 0 {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v105,v30 * 0x58,8);
        }
        v52 = 1;
        v58 = 1;
        /* kuna: unstructured goto to label_10329e1ec */ panic!("kuna: unstructured goto to label_10329e1ec");
      }
      /* kuna: unstructured goto to label_10329e758 */ panic!("kuna: unstructured goto to label_10329e758");
    }
    v18._0_8_ = v32 as [u8; 8];
    v39 = v105;
    v52 = v106;
    if v106 <= 1 {
      /* kuna: unstructured goto to label_10329dc68 */ panic!("kuna: unstructured goto to label_10329dc68");
    }
  }
  else {
    __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
    v35 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x40,8) as *mut [u8; 16];
    if v35 != core::ptr::null_mut__ {
      *v35 = dat_106fe71c0;
      v52 = 1;
      v58 = 1;
      /* kuna: unstructured goto to label_10329e1f4 */ panic!("kuna: unstructured goto to label_10329e1f4");
    }
// label_10329e758:
    v13._0_16_ = __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x40);
    v39 = SUB168(v13._0_16_,0);
    v52 = SUB168(v13._0_16_,8);
  }
  if 0x15 <= v52 {
    /* kuna: unstructured goto to label_10329e7cc */ panic!("kuna: unstructured goto to label_10329e7cc");
  }
  __RINvNtNtNtNtCs8Mbv00yxnRz_4core5slice4sort6shared9smallsort25insertion_sort_shift_leftTjjjjNtNtCs8Xwf1g8Uyxg_8tools_ui12capture_name11CaptureNameENCINvMNtCshxvaOLs88l5_5alloc5sliceSB1m_11sort_by_keyjNCINvNtCscs23McpvJh7_8language6syntax19collect_layer_spansB1r_INtNtNtNtBa_4iter8adapters3map3MapINtNtCs3D23YHuNlAj_7deltadb4rope15RopeSliceChunksNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorENCNCNvNtCsjRfj4QlNGuc_5tools17diff_highlighting12capture_runs00ENCB6A_0NvMB1t_B1r_9from_nameEs4_0E0EB6E_(v39,v52,1,v18);
// label_10329dc68:
  v26._0_16_ = ZEXT816(8) << 0x40;
  v14._8_8_ = 0;
  v14._0_8_ = v85._8_8_;
  v85._0_16_ = v14._0_16_ << 0x40;
  v27 = 0;
  v87 = 0x8 as *mut [u8; 16];
  v15._8_8_ = 0;
  v15._0_8_ = v88._8_8_;
  v88._0_16_ = v15._0_16_ << 0x40;
  if v21 <= v20 { // branch-flip
    v52 = 0;
    v58 = 0;
    v35 = 0x8 as *mut [u8; 16];
  }
  else {
    v45 = 0;
    v54 = v20;
    loop {
      v52 = v106;
      if v45 < v106 {
        v41 = (v105 as i64 + v45 * 0x58) as *mut u64;
        v39 = v41[1] as *mut [u8; 16];
        if v39 <= v54 {
          v34 = v45 * 0x58 + 0x60;
          loop {
            v31 = v39;
            v18._0_8_ = *v41 as [u8; 8];
            v53[0x12] = *(&mut v41[2] as *mut [u8; 16]);
            v92 = v45;
            __RNvMs9_NtNtCshxvaOLs88l5_5alloc11collections11binary_heapINtB5_10BinaryHeapTjjINtNtCs8Mbv00yxnRz_4core3cmp7ReversejEjjEE4pushCsjRfj4QlNGuc_5tools(v26,v18);
            v45 += 1;
            v52 = v106;
            if v106 <= v45 {
              break;
            }
            v41 = (v105 as i64 + v45 * 0x58) as *mut u64;
            v39 = *(&mut (*v105)[v34] as *mut *mut [u8; 16]);
            v34 += 0x58;
            if !(v39 <= v54) {
              break;
            }
          }
        }
      }
      if v85._0_8_ != 0 { // branch-flip
        loop {
          v39 = *((v26._8_8_ + 0x10) as *mut *mut [u8; 16]);
          v49 = v54 > v39 || v39 == v54;
          if v54 <= v39 && v39 != v54 {
            break;
          }
          __RNvMs9_NtNtCshxvaOLs88l5_5alloc11collections11binary_heapINtB5_10BinaryHeapTjjINtNtCs8Mbv00yxnRz_4core3cmp7ReversejEjjEE3popCsjRfj4QlNGuc_5tools(v18,v26);
          if !(v85._0_8_ != 0) {
            break;
          }
        }
        v52 = v106;
        v35 = v105;
        v39 = v21;
        if v45 < v106 && v105 != core::ptr::null_mut__ {
// label_10329dd98:
          v35 = *((v105 as i64 + v45 * 0x58 + 8) as *mut *mut [u8; 16]);
          v39 = v21;
          if v35 <= v21 {
            v39 = v35;
          }
          v35 = v105;
        }
      }
      else {
        v49 = 1;
        v35 = v105;
        v39 = v21;
        if v45 < v52 && v105 != core::ptr::null_mut__ {
          /* kuna: unstructured goto to label_10329dd98 */ panic!("kuna: unstructured goto to label_10329dd98");
        }
      }
      if v49 {
        v50 = 0xffffffffffffffff;
        v40 = v39;
        v52 = v88._0_8_;
        if v88._0_8_ == v27 {
          /* kuna: unstructured goto to label_10329de1c */ panic!("kuna: unstructured goto to label_10329de1c");
        }
      }
      else {
        v36 = *((v26._8_8_ + 0x20) as *mut u64);
        if v52 <= v36 {
          /* kuna: unstructured goto to label_10329e7c0 */ panic!("kuna: unstructured goto to label_10329e7c0");
        }
        v40 = *((v26._8_8_ + 0x10) as *mut *mut [u8; 16]);
        if v39 <= *((v26._8_8_ + 0x10) as *mut *mut [u8; 16]) {
          v40 = v39;
        }
        __RNvXsF_NtCs8Xwf1g8Uyxg_8tools_ui12capture_nameNtB5_11CaptureNameNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(v18,v35 as i64 + v36 * 0x58 + 0x20);
        v22 = v31;
        v68 = v90;
        v69._8_8_ = v92;
        v69._0_8_ = v91;
        v70 = v93;
        v71 = CONCAT44(v95,v94);
        v39 = v40;
        v50 = v18._0_8_;
        v52 = v88._0_8_;
        if v88._0_8_ == v27 {
// label_10329de1c:
          __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtNtCsbUEgOCc5a7I_12futures_util6stream15futures_ordered12OrderWrapperINtNtCs8Mbv00yxnRz_4core6result6ResultIB1Y_INtNtCs3D23YHuNlAj_7deltadb6client7ReplicaNtNtB2J_8worktree8WorktreeENtCs6SvTSpOxgPN_6anyhow5ErrorENtNtCsknDSj2gI8Pz_4gpui4util7TimeoutEEE8grow_oneCsjRfj4QlNGuc_5tools(&mut v27);
          v40 = v39;
        }
      }
      v35 = v87;
      v39 = &mut v87[v52 * 4];
      *(*v39 as *mut i64) = v40 as i64 - v54 as i64;
      *(&mut (*v39)[8] as *mut [u8; 8]) = v50;
      *(v39[1] as *mut *mut [u8; 16]) = v22;
      *(&mut v39[1][8] as *mut *mut [u8; 16]) = v68;
      *(v39[2] as *mut u64) = v69._0_8_;
      *(&mut v39[2][8] as *mut u64) = v69._8_8_;
      v53 = &mut v22 as *mut [u8; 16];
      v6._8_8_ = v71;
      v6._0_8_ = v70;
      v39[3] = v6._0_16_;
      v52 += 1;
      v88._0_8_ = v52;
      v54 = v40;
      if !(v40 < v21) {
        break;
      }
    }
    v58 = v27;
    if v26._0_8_ != 0 {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v26._8_8_,v26._0_8_ * 0x28,8);
    }
  }
  if v106 != 0 {
    v54 = &mut v105[2];
    v45 = v106;
    loop {
      __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCs8Xwf1g8Uyxg_8tools_ui12capture_name11CaptureNameECsjRfj4QlNGuc_5tools(v54);
      v54 = &mut v54[5][8] as *mut [u8; 16];
      v45 -= 1;
      if !(v45 != 0) {
        break;
      }
    }
  }
  if v30 != 0 {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v105,v30 * 0x58,8);
  }
  __RNvXsN_Csj9kP1hwAPBv_11tree_sitterNtB5_11QueryCursorNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(&mut v23);
  a4 = v63;
  v54 = v64;
// label_10329e1f4:
  v18._0_16_ = ZEXT816(8) << 0x40;
  v90 = core::ptr::null_mut__;
  __RINvXNtNtCshxvaOLs88l5_5alloc3vec14spec_from_elemINtB5_3VecTINtNtNtCs8Mbv00yxnRz_4core3ops5range5RangemENtNtCs8Xwf1g8Uyxg_8tools_ui12capture_name11CaptureNameEENtB3_12SpecFromElem9from_elemNtNtB7_5alloc6GlobalECsjRfj4QlNGuc_5tools(v62,v18,a4);
  v40 = &mut v35[v52 * 4];
  v39 = v35;
  if v52 != 0 {
    v52 = 0;
    v64 = (v57 as i64 + 0x10) as *mut [u8; 16];
    v34 = *(&mut (*v62)[8] as *mut i64);
    v45 = *(v62[1] as *mut u64);
    v42 = v35;
    v36 = a4;
    v38 = v54;
    loop {
      v39 = &mut v42[4];
      v43 = *(&mut (*v42)[8] as *mut *mut [u8; 16]);
      if v43 == 0xfffffffffffffffe as *mut [u8; 16] {
        break;
      }
      v70 = *(&mut v42[2][8] as *mut u64);
      v68 = *(v42[1] as *mut *mut [u8; 16]);
      v69._0_16_ = *(&mut v42[1][8] as *mut [u8; 16]);
      v72 = SUB168(v42[3],8);
      v71 = SUB168(v42[3],0);
      v1 = &mut (*v38)[*(*v42 as *mut i64)] as *mut [u8; 16];
      v22 = v43;
      if v36 <= v52 { // branch-flip
// label_10329e2c8:
        if v52 < v36 {
          v48 = 0;
          v46 = (v34 + v52 * 0x18) as *mut i64;
          v54 = (v52 - a4) as *mut [u8; 16];
          v41 = (v64 as i64 + v52 * 0x28) as *mut u64;
          loop {
            v51 = v41[-1] as *mut [u8; 16];
            if v1 <= v51 {
              break;
            }
            v42 = v51;
            if v51 <= v38 {
              v42 = v38;
            }
            v43 = *v41 as *mut [u8; 16];
            if v1 <= (*v41 as *mut [u8; 16]) {
              v43 = v1;
            }
            if v42 < v43 && v22 != 0xffffffffffffffff as *mut [u8; 16] {
              if v52 + v48 < v45 {
                __RNvXsF_NtCs8Xwf1g8Uyxg_8tools_ui12capture_nameNtB5_11CaptureNameNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(v18,&mut v22);
                v55 = v46[2];
                if v55 == *v46 {
                  __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecNtNtCs8Xwf1g8Uyxg_8tools_ui25external_edits_navigation8FileLinkE8grow_oneBQ_(v46);
                }
                v2 = (v46[1] + v55 * 0x40) as *mut i32;
                *v2 = (v42 as i32 - v51 as i32) + 1;
                v2[1] = (v43 as i32 - v51 as i32) + 1;
                *(&mut v2[2] as *mut [u8; 8]) = v18._0_8_;
                *(&mut v2[4] as *mut *mut [u8; 16]) = v31;
                *(&mut v2[6] as *mut *mut [u8; 16]) = v90;
                *(&mut v2[8] as *mut u64) = v91;
                v8._8_8_ = v93;
                v8._0_8_ = v92;
                *(&mut v2[10] as *mut [u8; 16]) = v8._0_16_;
                *(&mut v2[0xe] as *mut u64) = CONCAT44(v95,v94);
                v46[2] = v55 + 1;
                /* kuna: unstructured goto to label_10329e34c */ panic!("kuna: unstructured goto to label_10329e34c");
              }
              v13._0_16_ = __RNvNtCs8Mbv00yxnRz_4core9panicking18panic_bounds_check(v52 + v48,v45,0x109693b68);
              v78 = SUB168(v13._0_16_,8);
              v82 = SUB168(v13._0_16_,0);
              v62 = v40;
// label_10329e790:
              __RNvNtCs8Mbv00yxnRz_4core9panicking18panic_bounds_check(v82,v78,0x1096926c0);
// label_10329e79c:
              v38 = __RNvNtCs8Mbv00yxnRz_4core9panicking18panic_bounds_check(0,0,0x109693b50) as *mut [u8; 16];
// label_10329e7b0:
              v13._0_16_ = __RNvNtCs8Mbv00yxnRz_4core9panicking18panic_bounds_check(v38,v51,0x1096926d8);
              v52 = SUB168(v13._0_16_,8);
              v36 = SUB168(v13._0_16_,0);
              v53 = v54;
              /* kuna: unstructured goto to label_10329e7c0 */ panic!("kuna: unstructured goto to label_10329e7c0");
            }
// label_10329e34c:
            v41 = &mut v41[5];
            v48 += 1;
            v46 = &mut v46[3];
            if !(&mut (*v54)[v48] != core::ptr::null_mut__) {
              break;
            }
          }
          v43 = v22;
          v36 = v63;
        }
      }
      else {
        v41 = (v64 as i64 + v52 * 0x28) as *mut u64;
        loop {
          v44 = &mut v41[5];
          if v38 < (*v41 as *mut [u8; 16]) {
            /* kuna: unstructured goto to label_10329e2c8 */ panic!("kuna: unstructured goto to label_10329e2c8");
          }
          v52 += 1;
          v41 = v44;
          if !(v36 != v52) {
            break;
          }
        }
        v52 = v36;
      }
      if v43 != 0xffffffffffffffff as *mut [u8; 16] {
        __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCs8Xwf1g8Uyxg_8tools_ui12capture_name11CaptureNameECsjRfj4QlNGuc_5tools(&mut v22);
      }
      v42 = v39;
      v38 = v1;
      if !(v39 != v40) {
        break;
      }
    }
  }
  if v40 as i64 - v39 as i64 != 0 {
    v52 = ((v40 as i64 - v39 as i64) as u64) >> 6;
    v46 = &mut (*v39)[8] as *mut i64;
    loop {
      if *v46 != -1 {
        __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCs8Xwf1g8Uyxg_8tools_ui12capture_name11CaptureNameECsjRfj4QlNGuc_5tools(v46);
      }
      v46 = &mut v46[8];
      v52 -= 1;
      if !(v52 != 0) {
        break;
      }
    }
  }
  if v58 != 0 {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v35,v58 << 6,8);
  }
  __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtCs3D23YHuNlAj_7deltadb4rope4RopeNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorEECsjRfj4QlNGuc_5tools(v60);
  if v59 != 0 {
    v47 = (*v61 as i64 + 8) as *mut *mut [u8; 16];
    loop {
      __RNvXsg_Csj9kP1hwAPBv_11tree_sitterNtB5_4TreeNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(&mut v47[-1]);
      v34 = *(**v47 as *mut i64);
      *(**v47 as *mut i64) = v34 + -1;
      LORelease();
      if v34 == 1 {
        DataMemoryBarrier(2,1);
        __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtCscs23McpvJh7_8language8LanguageE9drop_slowBI_(v47);
      }
      v47 = &mut v47[5];
      v59 -= 1;
      if !(v59 != 0) {
        break;
      }
    }
  }
  if *a1 == 0 {
    return;
  }
  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v61,*a1 * 0x28,8);
  return;
// label_10329e7c0:
  v13._0_16_ = __RNvNtCs8Mbv00yxnRz_4core9panicking18panic_bounds_check(v36,v52,0x109692b58);
  v52 = SUB168(v13._0_16_,8);
  v39 = SUB168(v13._0_16_,0);
// label_10329e7cc:
  __RINvNtNtNtCs8Mbv00yxnRz_4core5slice4sort6stable14driftsort_mainTjjjjNtNtCs8Xwf1g8Uyxg_8tools_ui12capture_name11CaptureNameENCINvMNtCshxvaOLs88l5_5alloc5sliceSBZ_11sort_by_keyjNCINvNtCscs23McpvJh7_8language6syntax19collect_layer_spansB14_INtNtNtNtB8_4iter8adapters3map3MapINtNtCs3D23YHuNlAj_7deltadb4rope15RopeSliceChunksNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorENCNCNvNtCsjRfj4QlNGuc_5tools17diff_highlighting12capture_runs00ENCB6c_0NvMB16_B14_9from_nameEs4_0E0INtNtB25_3vec3VecBZ_EEB6g_(v39,v52,v18);
  /* kuna: unstructured goto to label_10329dc68 */ panic!("kuna: unstructured goto to label_10329dc68");
}