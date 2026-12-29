// Kuna 1.906 unsafe Rust pseudocode, not original or necessarily buildable source.
// Binary SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// Address: 0x105dd73a8
// Symbol: __RNvMsf_NtCs3D23YHuNlAj_7deltadb13worktree_textINtB5_16WorktreeTextFileNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE24supersede_foreign_deltasB7_
// Demangled: <deltadb::worktree_text::WorktreeTextFile<delta_collections::allocator::ArcAllocator>>::supersede_foreign_deltas

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMsf_NtCs3D23YHuNlAj_7deltadb13worktree_textINtB5_16WorktreeTextFileNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE24supersede_foreign_deltasB7_(mut a0: *mut (), mut a1: *mut [u8; 16], mut a2: *mut [u8; 16]) -> u64
{
  let mut v1: u64; // x10 | x11 | x12 | x20
  let mut v2: u64; // stack - 0x758 | x22
  let mut v3: u8; // w24
  let mut v4: u8; // stack - 0xb54 | w8 | w9
  let mut v5: u32; // tmp
  let mut v6: [u8; 16]; // d1 | q1 | stack - 0x757 | stack - 0x758 | stack - 0x75f | stack - 0x760 | stack - 0x7a0
  let mut v7: [u8; 16]; // q0 | q2 | stack - 0x747 | stack - 0x748 | stack - 0x790
  let mut v8: [u8; 16]; // q0 | stack - 0x1a0 | stack - 0x1c4 | stack - 0x1c8 | stack - 0x1d0 | stack - 0x218 | w8
  let mut v9: u8; // stack - 0x570
  let mut v10: [u8; 7]; // stack - 0x56f
  let mut v11: [u8; 8]; // stack - 0xad8
  let mut v12: [i64; 3]; // stack - 0xad0 | x8 | x9
  let mut v13: i64; // stack - 0x778 | stack - 0x9c0 | x20
  let mut v14: [u8; 184]; // stack - 0x8a8
  let mut v15: [i64; 8]; // stack - 0x7f0 | x8
  let mut v16: u64; // d0 | stack - 0x1c0 | stack - 0x1f0 | stack - 0x250 | stack - 0x580 | stack - 0x770 | stack - 0xaf0 | stack - 0xb28 | x10 | x8 | x9
  let mut v17: [u8; 16]; // d0 | q0 | stack - 0x1b8 | stack - 0x1c0 | stack - 0x1e8 | stack - 0x1f0 | stack - 0x230 | stack - 0x580 | stack - 0xaf0 | x0 | x10 | x20 | x27 | x8 | x9
  let mut v18: [u8; 16]; // q0 | stack - 0xa0 | x21 | x8
  let mut v19: i64; // stack - 0x778 | x20 | x8
  let mut v20: [u8; 224]; // stack - 0x660
  let mut v21: [i64; 2]; // stack - 0x210 | x8
  let mut v22: u64; // d0 | stack - 0x1c0 | stack - 0x1f0 | stack - 0x580 | stack - 0xaf0 | x10 | x20 | x27 | x8 | x9
  let mut v23: u64; // stack - 0x250 | x8
  let mut v24: u64; // d0 | stack - 0x580 | stack - 0x770 | stack - 0x7b0 | x19 | x8
  let mut v25: bool; // cy | tmpcy | tmpzr | w10 | zr
  let mut v26: i32; // w0 | w8
  let mut v27: *mut u64; // x0 | x20 | x25 | x8
  let mut v28: *mut u64; // stack - 0x750 | x0 | x22
  let mut v29: u8; // w8
  let mut v30: u8; // stack - 0x558 | stack - 0x768 | w20 | w8
  let mut v31: *mut i64; // stack - 0x578 | stack - 0xab8 | x10 | x8
  let mut v32: *mut u64; // stack - 0xae0 | x0 | x10 | x15 | x8
  let mut v33: i64; // stack - 0x90 | stack - 0xb50 | x10 | x12 | x8
  let mut v34: u64; // d0 | stack - 0x1c0 | stack - 0x1f0 | stack - 0x580 | stack - 0xaf0 | x10 | x8 | x9
  let mut v35: i64; // stack - 0x578 | x0 | x11 | x22 | x25 | x8
  let mut v36: *mut u64; // x20 | x8
  let mut v37: u64; // stack - 0x1f8 | x11 | x25 | x8 | x9
  let mut v38: *mut u64; // x8
  let mut v39: i64; // stack - 0x778 | x20 | x8 | x9
  let mut v40: u64; // stack - 0xb48 | x11 | x9
  let mut v41: u64; // x12
  let mut v42: *mut u64; // stack - 0xb10 | stack - 0xb20 | x16 | x8
  let mut v43: u64; // stack - 0xaf8 | x11 | x17 | x3 | x8
  let mut v44: i64; // x19
  let mut v45: u64; // d0 | stack - 0x760 | stack - 0x767 | stack - 0x98 | x0 | x19 | x21
  let mut v46: u64; // stack - 0x770 | stack - 0xae8 | x19 | x2 | x8
  let mut v47: u64; // stack - 0xb08 | x10 | x20
  let mut v48: i64; // x20 | x22
  let mut v49: *mut [u8; 16]; // x21
  let mut v50: u64; // d0 | stack - 0x1c0 | stack - 0x1f0 | stack - 0x580 | stack - 0xaf0 | x10 | x11 | x12 | x20 | x21 | x23 | x27 | x8 | x9
  let mut v51: u64; // stack - 0x1f8 | stack - 0xaf8 | x11 | x17 | x20 | x23 | x25 | x3 | x8 | x9
  let mut v52: *mut (); // x27
  let mut v53: u64; // x28
  let mut v54: [u8; 16]; // q0 | stack - 0x570 | stack - 0x767 | stack - 0x770
  let mut v55: *mut [u8; 16]; // stack - 0xb38 | x1 | x19 | x21 | x23 | x24 | x8
  let mut v56: u64; // stack - 0x580 | stack - 0xb28 | x8
  let mut v57: *mut u64; // stack - 0xb10 | x16 | x8
  let mut v58: *mut i64; // stack - 0x578 | stack - 0xab8 | x20 | x8 | x9
  let mut v59: u64; // d0 | stack - 0x7b0 | stack - 0x9b8
  let mut v60: u64; // q0 | stack - 0x7a8 | stack - 0x9b0
  let mut v61: u64; // d1 | stack - 0x7a0 | stack - 0x9a8
  let mut v62: u64; // q1 | stack - 0x798 | stack - 0x9a0
  let mut v63: [u8; 16]; // q2 | stack - 0x790 | stack - 0x998
  let mut v64: [u8; 16]; // q1 | stack - 0x988
  let mut v65: [u8; 16]; // q3 | stack - 0x978
  let mut v66: [u8; 16]; // q0 | stack - 0x968
  let mut v67: u64; // d2 | stack - 0x958
  let mut v68: u64; // q2 | stack - 0x950
  let mut v69: u64; // d3 | stack - 0x948
  let mut v70: u64; // q3 | stack - 0x940
  let mut v71: [u8; 16]; // q4 | stack - 0x938
  let mut v72: u64; // d1 | stack - 0x928
  let mut v73: u64; // q1 | stack - 0x920
  let mut v74: u64; // d2 | stack - 0x918
  let mut v75: u64; // q2 | stack - 0x910
  let mut v76: u64; // d3 | stack - 0x908
  let mut v77: u64; // q3 | stack - 0x900
  let mut v78: u64; // d4 | stack - 0x8f8
  let mut v79: u64; // q4 | stack - 0x8f0
  let mut v80: u64; // d0 | stack - 0x8e8
  let mut v81: u64; // q0 | stack - 0x8e0
  let mut v82: u64; // d1 | stack - 0x8d8
  let mut v83: u64; // q1 | stack - 0x8d0
  let mut v84: u64; // d2 | stack - 0x8c8
  let mut v85: u64; // q2 | stack - 0x8c0
  let mut v86: u64; // d3 | stack - 0x8b8
  let mut v87: u64; // q3 | stack - 0x8b0
  let mut v88: u64; // q0 | stack - 0x7a8
  let mut v89: u64; // d0 | stack - 0x580 | stack - 0x770 | x0 | x19 | x8
  let mut v90: u32; // stack - 0x767 | stack - 0x768
  let mut v91: u32; // stack - 0x764 | w8
  let mut v92: u8; // stack - 0x760
  let mut v93: [u8; 7]; // stack - 0x75f
  let mut v94: u8; // stack - 0x758
  let mut v95: [u8; 7]; // stack - 0x757
  let mut v96: *mut u64; // stack - 0x750 | x0 | x22
  let mut v97: u8; // stack - 0x748
  let mut v98: [u8; 7]; // stack - 0x747
  let mut v99: u64; // d1 | stack - 0x740
  let mut v100: u64; // q1 | stack - 0x738
  let mut v101: [u8; 16]; // q2 | stack - 0x730
  let mut v102: u64; // d1 | stack - 0x720
  let mut v103: u64; // q1 | stack - 0x718
  let mut v104: u64; // d2 | stack - 0x710
  let mut v105: u64; // q2 | stack - 0x708
  let mut v106: u64; // d1 | stack - 0x700
  let mut v107: u64; // q1 | stack - 0x6f8
  let mut v108: u64; // d2 | stack - 0x6f0
  let mut v109: u64; // q2 | stack - 0x6e8
  let mut v110: u64; // d1 | stack - 0x6e0
  let mut v111: u64; // q1 | stack - 0x6d8
  let mut v112: u64; // d2 | stack - 0x6d0
  let mut v113: u64; // q2 | stack - 0x6c8
  let mut v114: u64; // d1 | stack - 0x6c0
  let mut v115: u64; // q1 | stack - 0x6b8
  let mut v116: u64; // d2 | stack - 0x6b0
  let mut v117: u64; // q2 | stack - 0x6a8
  let mut v118: u64; // d0 | stack - 0x6a0
  let mut v119: u64; // q0 | stack - 0x698
  let mut v120: u64; // d1 | stack - 0x690
  let mut v121: u64; // q1 | stack - 0x688
  let mut v122: [u8; 16]; // q0 | stack - 0x680
  let mut v123: [u8; 16]; // q1 | stack - 0x670
  let mut v124: u8; // stack - 0x578 | stack - 0x768 | w10 | w9
  let mut v125: [u8; 7]; // stack - 0x577
  let mut v126: u8; // stack - 0x570
  let mut v127: [u8; 7]; // stack - 0x56f
  let mut v128: u32; // stack - 0x568
  let mut v129: u32; // stack - 0x564
  let mut v130: u64; // q0 | stack - 0x218 | stack - 0x560 | x8
  let mut v131: u64; // stack - 0x558 | stack - 0x748 | x10
  let mut v132: u64; // stack - 0x248
  let mut v133: u64; // stack - 0x240 | stack - 0x570 | x8
  let mut v134: u32; // stack - 0x1c7 | stack - 0x238 | stack - 0x557 | w8
  let mut v135: [u8; 3]; // stack - 0x234
  let mut v136: u64; // d0 | q0 | stack - 0x1b8 | stack - 0x1e8 | stack - 0x230 | stack - 0x578
  let mut v137: u64; // d0 | q0 | stack - 0x1b0 | stack - 0x1e0 | stack - 0x228 | stack - 0x570
  let mut v138: u64; // d0 | q0 | stack - 0x1a8 | stack - 0x1d8 | stack - 0x220
  let mut v139: u64; // q0 | stack - 0x1d0 | stack - 0x218
  let mut v140: u64; // stack - 0x200 | x8 | x9
  let mut v141: u64; // stack - 0x1f8 | x8 | x9
  let mut v142: [u8; 16]; // d0 | q0 | stack - 0x1b0 | stack - 0x1b8 | stack - 0x1e0 | stack - 0x1e8 | stack - 0x228 | stack - 0x230
  let mut v143: u64; // q0 | stack - 0x1a8 | stack - 0x1d8 | stack - 0x220
  let mut v144: u64; // stack - 0x1d0 | stack - 0x218
  let mut v145: u32; // stack - 0x1c8
  let mut v146: u32; // stack - 0x1c4 | w8
  let mut v147: [u8; 16]; // d0 | q0 | q1 | stack - 0x1a8 | stack - 0x1b0 | stack - 0x1d8 | stack - 0x1e0 | stack - 0x220 | stack - 0x228
  let mut v148: [u8; 16]; // q1 | stack - 0x90 | x8
  let mut v149: u8; // stack - 0x78 | w8
  
  __RNvXsd_NtCs3D23YHuNlAj_7deltadb13worktree_textINtB5_16WorktreeTextFileNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorENtNtCs8Mbv00yxnRz_4core5clone5Clone5cloneB7_(v11);
  if __RNvMs6_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB5_13FragmentIndexNtNtB7_5delta7DeltaIdNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE24supersede_foreign_deltasB7_(v11,a2) != 0 { // branch-flip
    if v12[0] != 0 { // branch-flip
      if v58 == core::ptr::null_mut__ {
        v16 = 0;
        v31 = v12;
        /* kuna: unstructured goto to label_105dd7450 */ panic!("kuna: unstructured goto to label_105dd7450");
      }
// label_105dd84e8:
      __RNvNtCs8Mbv00yxnRz_4core9panicking9panic_fmt(0x1091c1f18 as *mut u8,0x5b,0x10992fd68);
// label_105dd8500:
      __RNCINvNtNtCs3D23YHuNlAj_7deltadb13worktree_text18content_projection20plan_content_changesNtNtB8_7storage16StorageAllocatorB1p_E0B8_(&mut v16,v55);
      v45 = *(&mut v49[0xe][9] as *mut u64);
      v92 = ((v45 as u64) >> 0x38) as u8;
      v91 = ((v45 as u64) >> 0x18) as u32;
      v90._1_3_ = v45 as [u8; 3];
      v94 = ((*(&mut v49[0xf][1] as *mut u64) as u64) >> 0x38) as u8;
      v93 = *(&mut v49[0xf][1] as *mut u64) as [u8; 7];
      v96 = SUB168(*(&mut v49[0xf][9] as *mut [u8; 16]),7);
      v95 = SUB167(*(&mut v49[0xf][9] as *mut [u8; 16]),0);
      v98 = ((v131 as u64) >> 8) as [u8; 7];
      v97 = v131 as u8;
      v90 = CONCAT31(v90._1_3_,v124);
      v89 = v16;
      v28 = v96;
// label_105dd8394:
      v19 = 0;
      if v56 != 0 {
        v19 = 0;
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v57,v56 << 6,8);
        v28 = v96;
      }
      v96 = v28;
      if v23 != 0 {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v132,v23 << 6,8);
      }
// label_105dd80dc:
      v39 = v19;
      v88 = CONCAT44(v91,v90);
      v6._1_7_ = v93;
      v6[0] = v92;
      v6[8] = v94;
      v6._9_7_ = v95;
      v24 = v89;
      v7[8] = v97;
      v7._0_8_ = v96 as u64;
      v7._9_7_ = v98;
      if v19 == 0 {
        v45 = __RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtNtCs3D23YHuNlAj_7deltadb13worktree_text22InvalidFragmentLineageE4fromB1n_(&mut v24);
        /* kuna: unstructured goto to label_105dd7418 */ panic!("kuna: unstructured goto to label_105dd7418");
      }
      *(v49[10] as *mut u64) = v118;
      *(&mut v49[10][8] as *mut u64) = v119;
      *(v49[0xb] as *mut u64) = v120;
      *(&mut v49[0xb][8] as *mut u64) = v121;
      *(v49[6] as *mut u64) = v110;
      *(&mut v49[6][8] as *mut u64) = v111;
      *(v49[7] as *mut u64) = v112;
      *(&mut v49[7][8] as *mut u64) = v113;
      *(v49[8] as *mut u64) = v114;
      *(&mut v49[8][8] as *mut u64) = v115;
      *(v49[9] as *mut u64) = v116;
      *(&mut v49[9][8] as *mut u64) = v117;
      *(v49[2] as *mut u64) = v102;
      *(&mut v49[2][8] as *mut u64) = v103;
      *(v49[3] as *mut u64) = v104;
      *(&mut v49[3][8] as *mut u64) = v105;
      *(v49[4] as *mut u64) = v106;
      *(&mut v49[4][8] as *mut u64) = v107;
      *(v49[5] as *mut u64) = v108;
      *(&mut v49[5][8] as *mut u64) = v109;
      *(*v49 as *mut u64) = v99;
      *(&mut (*v49)[8] as *mut u64) = v100;
      v49[1] = v101._0_16_;
      v49[0xc] = v122._0_16_;
      v49[0xd] = v123._0_16_;
      __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtCs3D23YHuNlAj_7deltadb14fragment_index13FragmentIndexNtNtBG_5delta7DeltaIdNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorEEBG_(&mut v13);
      v59 = v24;
      v60 = v88;
      v61 = v6._0_8_;
      v62 = v6._8_8_;
      v80 = *(v49[10] as *mut u64);
      v81 = *(&mut v49[10][8] as *mut u64);
      v82 = *(v49[0xb] as *mut u64);
      v83 = *(&mut v49[0xb][8] as *mut u64);
      v84 = *(v49[0xc] as *mut u64);
      v85 = *(&mut v49[0xc][8] as *mut u64);
      v86 = *(v49[0xd] as *mut u64);
      v87 = *(&mut v49[0xd][8] as *mut u64);
      v72 = *(v49[6] as *mut u64);
      v73 = *(&mut v49[6][8] as *mut u64);
      v74 = *(v49[7] as *mut u64);
      v75 = *(&mut v49[7][8] as *mut u64);
      v76 = *(v49[8] as *mut u64);
      v77 = *(&mut v49[8][8] as *mut u64);
      v78 = *(v49[9] as *mut u64);
      v79 = *(&mut v49[9][8] as *mut u64);
      v66._0_16_ = v49[2];
      v67 = *(v49[3] as *mut u64);
      v68 = *(&mut v49[3][8] as *mut u64);
      v69 = *(v49[4] as *mut u64);
      v70 = *(&mut v49[4][8] as *mut u64);
      v71._0_16_ = v49[5];
      v64._0_16_ = *v49;
      v65._0_16_ = v49[1];
      v63._0_16_ = v7._0_16_;
      v13 = v39;
      if v15[0] != 0 {
        __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtCs3D23YHuNlAj_7deltadb4rope4RopeNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorEEBG_(v15);
      }
      v15[0] = 0;
    }
    else {
      v16 = 1;
      if v58 == core::ptr::null_mut__ {
        v16 = 2;
      }
      v31 = v58;
// label_105dd7450:
      v128 = 0;
      v127 = ((v11 as u64) >> 8) as [u8; 7];
      v126 = SUB81(v11,0);
      v125 = ((v31 as u64) >> 8) as [u8; 7];
      v124 = v31 as u8;
      __RNvMsp_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_11BTreeCursorINtNtCs3D23YHuNlAj_7deltadb14fragment_index8FragmentNtNtB18_5delta7DeltaIdEuNtNtB7_9allocator12ArcAllocatorE13seek_to_startB18_(&mut v16);
      memcpy(v17,&mut v16,0x120);
      __RNvXNtNtCshxvaOLs88l5_5alloc3vec14spec_from_iterINtB4_3VecTINtNtCs3D23YHuNlAj_7deltadb14fragment_index10FragmentIdNtNtB10_5delta7DeltaIdENtBY_6LengthEEINtB2_12SpecFromIterBU_INtNtNtNtCs8Mbv00yxnRz_4core4iter8adapters3map3MapINtNtB2R_6filter6FilterINtNtNtB2T_7sources7from_fn6FromFnNCNvMso_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB4D_5BTreeINtBY_8FragmentB1O_ENtNtB4F_9allocator12ArcAllocatorE4iter0ENCNvMs6_BY_INtBY_13FragmentIndexB1O_B5P_E17visible_fragments0ENCB6v_s_0EE9from_iterB10_(v18,v17);
      v31 = *((a0 as i64 + 0x20) as *mut *mut i64);
      if *((a0 as i64 + 8) as *mut i64) != 0 { // branch-flip
        if v31 != core::ptr::null_mut__ {
          /* kuna: unstructured goto to label_105dd84e8 */ panic!("kuna: unstructured goto to label_105dd84e8");
        }
        v16 = 0;
        v31 = (a0 as i64 + 8) as *mut i64;
      }
      else {
        v16 = 1;
        if v31 == core::ptr::null_mut__ {
          v16 = 2;
        }
      }
      v128 = 0;
      v127 = ((a0 as u64) >> 8) as [u8; 7];
      v126 = SUB81(a0,0);
      v125 = ((v31 as u64) >> 8) as [u8; 7];
      v124 = v31 as u8;
      __RNvMsp_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_11BTreeCursorINtNtCs3D23YHuNlAj_7deltadb14fragment_index8FragmentNtNtB18_5delta7DeltaIdEuNtNtB7_9allocator12ArcAllocatorE13seek_to_startB18_(&mut v16);
      memcpy(v17,&mut v16,0x120);
      __RNvXNtNtCshxvaOLs88l5_5alloc3vec14spec_from_iterINtB4_3VecTINtNtCs3D23YHuNlAj_7deltadb14fragment_index10FragmentIdNtNtB10_5delta7DeltaIdENtBY_6LengthEEINtB2_12SpecFromIterBU_INtNtNtNtCs8Mbv00yxnRz_4core4iter8adapters3map3MapINtNtB2R_6filter6FilterINtNtNtB2T_7sources7from_fn6FromFnNCNvMso_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB4D_5BTreeINtBY_8FragmentB1O_ENtNtB4F_9allocator12ArcAllocatorE4iter0ENCNvMs6_BY_INtBY_13FragmentIndexB1O_B5P_E17visible_fragments0ENCB6v_s_0EE9from_iterB10_(&mut v19,v17);
      if v148._0_8_ != CONCAT44(v91,v90) {
// label_105dd75f0:
        if v19 != 0 {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v89,v19 << 6,8);
        }
        if v18._0_8_ != 0 {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v18._8_8_,v18._0_8_ << 6,8);
        }
        v23 = 0;
        v132 = 8;
        v133 = 0;
        v55 = a1; // branch-flip
        if v12[0] != 0 {
          if v58 != core::ptr::null_mut__ {
            /* kuna: unstructured goto to label_105dd84e8 */ panic!("kuna: unstructured goto to label_105dd84e8");
          }
          v16 = 0;
          v58 = v12;
        }
        else {
          v16 = 1;
          if v58 == core::ptr::null_mut__ {
            v16 = 2;
          }
        }
        v128 = 0;
        v127 = ((v11 as u64) >> 8) as [u8; 7];
        v126 = SUB81(v11,0);
        v125 = ((v58 as u64) >> 8) as [u8; 7];
        v124 = v58 as u8;
        __RNvMsp_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_11BTreeCursorINtNtCs3D23YHuNlAj_7deltadb14fragment_index8FragmentNtNtB18_5delta7DeltaIdEuNtNtB7_9allocator12ArcAllocatorE13seek_to_startB18_(&mut v16);
        memcpy(v17,&mut v16,0x120);
        __RNvXNtNtCshxvaOLs88l5_5alloc3vec14spec_from_iterINtB4_3VecTINtNtCs3D23YHuNlAj_7deltadb14fragment_index10FragmentIdNtNtB10_5delta7DeltaIdENtBY_6LengthEEINtB2_12SpecFromIterBU_INtNtNtNtCs8Mbv00yxnRz_4core4iter8adapters3map3MapINtNtB2R_6filter6FilterINtNtNtB2T_7sources7from_fn6FromFnNCNvMso_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB4D_5BTreeINtBY_8FragmentB1O_ENtNtB4F_9allocator12ArcAllocatorE4iter0ENCNvMs6_BY_INtBY_13FragmentIndexB1O_B5P_E17visible_fragments0ENCB6v_s_0EE9from_iterB10_(&mut v16,v17);
        v56 = v16;
        v57 = CONCAT71(v125,v124) as *mut u64;
        v39 = CONCAT71(v127,v126);
        if v39 != 0 {
          v53 = *(*a2 as *mut u64);
          v3 = *((*a2 as i64 + 8) as *mut u8);
          v32 = (*a2 as i64 + 9) as *mut u64;
          v40 = *v32;
          v33 = *(&mut a2[1][1] as *mut i64);
          v4 = *((a0 as i64 + 0x310) as *mut u8);
          v46 = 0x10;
          if v3 == b'\0' {
            v46 = 0x14;
          }
          v42 = v57;
// label_105dd7704:
          v49 = v20 as *mut [u8; 16];
          v47 = v42[6];
          if v47 == 2 {
            /* kuna: unstructured goto to label_105dd7fd4 */ panic!("kuna: unstructured goto to label_105dd7fd4");
          }
          v34 = *v42;
          v43 = v42[7];
          v136 = v42[1];
          v137 = v42[2];
          v138 = v42[3];
          v139 = v42[4];
          v135 = ((*((v42 as i64 + 0x2c) as *mut u32) as u32) >> 8) as [u8; 3];
          v134._0_3_ = *((v42 as i64 + 0x29) as *mut u32) as [u8; 3];
          v134._3_1_ = *((v42 as i64 + 0x2c) as *mut u32) as u8;
          v16 = v42[1];
          v125 = (v42[2] >> 8) as [u8; 7];
          v124 = v42[2] as u8;
          v54 = *(&mut v42[3] as *mut [u8; 16]);
          v129 = SUB164(v54,0xc);
          v128 = SUB164(v54,8);
          v127 = SUB167(v54,1);
          v126 = SUB161(v54,0);
          if (v16 != v53 || (v124 != v3)) {
// label_105dd8294:
            __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
            v28 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x120,8) as *mut u64;
            if v28 == core::ptr::null_mut__ {
              __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x120); // return-dupe, warn: funcboundflow: fall-through reached the next function entry; truncating flow here
            }
            *v28 = 0;
            v28[2] = 0;
            v28[5] = 0;
            v28[0xb] = 0;
            v28[0xc] = 8;
            v28[0xd] = 0;
            *(&mut v28[0xf] as *mut u8) = 2;
            *(&mut v28[0x18] as *mut u8) = 2;
            *(&mut v28[0x1e] as *mut u8) = 2;
            v28[0x1f] = 0;
            v28[0x20] = 0;
            *(&mut v28[0x21] as *mut u8) = 0;
            v54 = *a1;
            v91 = SUB164(v54,0xc);
            v90 = SUB164(v54,8);
            v89 = SUB168(v54,0);
            v93 = ((*(a1[1] as *mut u64) as u64) >> 8) as [u8; 7];
            v92 = *(a1[1] as *mut u64) as u8;
            v95 = ((*(&mut a1[1][8] as *mut u64) as u64) >> 8) as [u8; 7];
            v94 = *(&mut a1[1][8] as *mut u64) as u8;
            v96 = v28;
// label_105dd8394:
            v97 = 4;
            v49 = v20 as *mut [u8; 16];
            /* kuna: unstructured goto to label_105dd8394 */ panic!("kuna: unstructured goto to label_105dd8394");
          }
          if v3 == b'\0' {
            if (CONCAT17(v126,v125) == *v32 && SUB168(v54,1) == *(&mut a2[1][1] as *mut i64)) && SUB164(v54,9) == *(&mut a2[1][9] as *mut i32) {
              /* kuna: unstructured goto to label_105dd77b8 */ panic!("kuna: unstructured goto to label_105dd77b8");
            }
            /* kuna: unstructured goto to label_105dd8294 */ panic!("kuna: unstructured goto to label_105dd8294");
          }
          if SUB168(v54,1) != v33 || CONCAT17(v126,v125) != v40 {
            /* kuna: unstructured goto to label_105dd8294 */ panic!("kuna: unstructured goto to label_105dd8294");
          }
// label_105dd77b8:
          if *(&mut v42[5] as *mut u8) & 1 == 0 {
            if v47 & 1 != 0 {
              /* kuna: unstructured goto to label_105dd8294 */ panic!("kuna: unstructured goto to label_105dd8294");
            }
            v17._0_16_ = *a2;
            v147._0_16_ = a2[1];
            v130 = *((a0 as i64 + 600) as *mut i64) + 0x10;
            v131 = 0;
            v124 = 0x2;
            v27 = __RINvMso_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB6_5BTreeNtNtCs3D23YHuNlAj_7deltadb13worktree_text20InsertionExtentEntryNtNtB8_9allocator12ArcAllocatorE12find_iterateKb1_NCINvB2_3getINtNtCs8Mbv00yxnRz_4core6option6OptionNtNtB11_5delta7DeltaIdEE0EB11_(0,&mut v16,v17) as *mut u64;
            if ((v27 != core::ptr::null_mut__ && (*v27 == v53)) && (*(&mut v27[1] as *mut u8) == v3)) {
              if v3 != b'\0' { // branch-flip
                if *((v27 as i64 + 0x11) as *mut i64) != v33 || *((v27 as i64 + 9) as *mut u64) != v40 {
                  /* kuna: unstructured goto to label_105dd7c04 */ panic!("kuna: unstructured goto to label_105dd7c04");
                }
              }
              else {
                v51 = (*((v27 as i64 + 9) as *mut u64) & 0xff00ff00ff00ff00) >> 8 | (*((v27 as i64 + 9) as *mut u64) & 0xff00ff00ff00ff) << 8;
                v51 = (v51 & 0xffff0000ffff0000) >> 0x10 | (v51 & 0xffff0000ffff) << 0x10;
                v50 = v51 >> 0x20 | v51 << 0x20;
                v51 = (*v32 & 0xff00ff00ff00ff00) >> 8 | (*v32 & 0xff00ff00ff00ff) << 8;
                v51 = (v51 & 0xffff0000ffff0000) >> 0x10 | (v51 & 0xffff0000ffff) << 0x10;
                v51 = v51 >> 0x20 | v51 << 0x20;
                if v50 != v51 { // branch-flip
// label_105dd7bf4:
                  v26 = 1;
                  if v50 < v51 {
                    v26 = -1;
                  }
                }
                else {
                  v51 = (*((v27 as i64 + 0x11) as *mut u64) & 0xff00ff00ff00ff00) >> 8 | (*((v27 as i64 + 0x11) as *mut u64) & 0xff00ff00ff00ff) << 8;
                  v51 = (v51 & 0xffff0000ffff0000) >> 0x10 | (v51 & 0xffff0000ffff) << 0x10;
                  v50 = v51 >> 0x20 | v51 << 0x20;
                  v51 = (*(&mut a2[1][1] as *mut u64) & 0xff00ff00ff00ff00) >> 8 | (*(&mut a2[1][1] as *mut u64) & 0xff00ff00ff00ff) << 8;
                  v51 = (v51 & 0xffff0000ffff0000) >> 0x10 | (v51 & 0xffff0000ffff) << 0x10;
                  v51 = v51 >> 0x20 | v51 << 0x20;
                  if v50 != v51 {
                    /* kuna: unstructured goto to label_105dd7bf4 */ panic!("kuna: unstructured goto to label_105dd7bf4");
                  }
                  v5 = (*((v27 as i64 + 0x19) as *mut u32) & 0xff00ff00) >> 8 | (*((v27 as i64 + 0x19) as *mut u32) & 0xff00ff) << 8;
                  v50 = (v5 >> 0x10 | v5 << 0x10) as u64;
                  v5 = (*(&mut a2[1][9] as *mut u32) & 0xff00ff00) >> 8 | (*(&mut a2[1][9] as *mut u32) & 0xff00ff) << 8;
                  v51 = (v5 >> 0x10 | v5 << 0x10) as u64;
                  if v50 != v51 {
                    /* kuna: unstructured goto to label_105dd7bf4 */ panic!("kuna: unstructured goto to label_105dd7bf4");
                  }
                  v26 = 0;
                }
                if v26 != 0 {
                  /* kuna: unstructured goto to label_105dd7c04 */ panic!("kuna: unstructured goto to label_105dd7c04");
                }
              }
              v36 = &mut v27[4];
              v27 = &mut v27[5];
            }
            else {
// label_105dd7c04:
              v35 = *((a0 as i64 + 0x2d0) as *mut i64);
              if v35 == 0 {
// label_105dd83ac:
                v46 = *(*a1 as *mut u64);
                v30 = *((*a1 as i64 + 8) as *mut u8);
                v45 = *(a1[1] as *mut u64);
                v2 = *(&mut a1[1][8] as *mut u64);
                __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
                v28 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x120,8) as *mut u64;
                if v28 == core::ptr::null_mut__ {
                  __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x120);
                }
                *v28 = 0;
                v28[2] = 0;
                v28[5] = 0;
                v28[0xb] = 0;
                v28[0xc] = 8;
                v28[0xd] = 0;
                *(&mut v28[0xf] as *mut u8) = 2;
                *(&mut v28[0x18] as *mut u8) = 2;
                *(&mut v28[0x1e] as *mut u8) = 2;
                v28[0x1f] = 0;
                v28[0x20] = 0;
                *(&mut v28[0x21] as *mut u8) = 0;
                v91 = *((*a1 as i64 + 0xc) as *mut u32);
                v90 = CONCAT31(*((*a1 as i64 + 9) as *mut u32) as [u8; 3],v30);
                v93 = ((v45 as u64) >> 8) as [u8; 7];
                v92 = v45 as u8;
                v95 = ((v2 as u64) >> 8) as [u8; 7];
                v94 = v2 as u8;
                v89 = v46;
                v96 = v28;
                /* kuna: unstructured goto to label_105dd8394 */ panic!("kuna: unstructured goto to label_105dd8394");
              }
              v48 = *((a0 as i64 + 0x2d8) as *mut i64);
              loop {
                v50 = *((v35 + 0x21a) as *mut u16) as u64;
                v52 = (v35 + 9) as *mut ();
                v44 = v50 << 5;
                v51 = 0xffffffffffffffff;
                v27 = (v35 + 0x158) as *mut u64;
                loop {
                  v36 = v27;
                  if v44 == 0 {
                    /* kuna: unstructured goto to label_105dd7ca0 */ panic!("kuna: unstructured goto to label_105dd7ca0");
                  }
                  v37 = *((v52 as i64 + -9) as *mut u64);
                  v29 = v37 < v53;
                  if v53 < v37 {
                    v29 = 0xff;
                  }
                  if (v53 == v37 && (v29 = v3 - *((v52 as i64 + -1) as *mut u8), v29 == b'\0')) {
                    v26 = memcmp(v32,v52,v46);
                    v29 = 0 < v26;
                    if v26 <= -1 {
                      v29 = 0xff;
                    }
                  }
                  v52 = (v52 as i64 + 0x20) as *mut ();
                  v27 = &mut v36[2];
                  v51 += 1;
                  v44 -= 0x20;
                  if !(v29 == 0x1) {
                    break;
                  }
                }
                v50 = v51;
                if v29 == b'\0' {
                  break;
                }
// label_105dd7ca0:
                if v48 == 0 {
                  /* kuna: unstructured goto to label_105dd83ac */ panic!("kuna: unstructured goto to label_105dd83ac");
                }
                v35 = *((v35 + v50 * 8 + 0x220) as *mut i64);
                v48 -= 1;
              }
              v36 = &mut v36[1];
            }
            __RNvMs7_NtCs3D23YHuNlAj_7deltadb13worktree_textINtB5_14InsertionStoreNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE24validated_insertion_runsB7_(&mut v16,a0 as i64 + 0x230,a2,*v36,*v27);
            if v16 != 0xffffffffffffffff { // branch-flip
              if v16 != 0 {
                __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(CONCAT71(v125,v124),v16 * 0x18,8);
              }
              v18._0_16_ = *a2;
              v148._0_16_ = a2[1];
              v130 = *((a0 as i64 + 600) as *mut i64) + 0x10;
              v131 = 0;
              v124 = 0x2;
              v27 = __RINvMso_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB6_5BTreeNtNtCs3D23YHuNlAj_7deltadb13worktree_text20InsertionExtentEntryNtNtB8_9allocator12ArcAllocatorE12find_iterateKb1_NCINvB2_3getINtNtCs8Mbv00yxnRz_4core6option6OptionNtNtB11_5delta7DeltaIdEE0EB11_(0,&mut v16,v18) as *mut u64;
              if ((v27 != core::ptr::null_mut__ && (*v27 == v53)) && (*(&mut v27[1] as *mut u8) == v3)) {
                if v3 != b'\0' { // branch-flip
                  if *((v27 as i64 + 0x11) as *mut i64) != v33 || *((v27 as i64 + 9) as *mut u64) != v40 {
                    /* kuna: unstructured goto to label_105dd7de0 */ panic!("kuna: unstructured goto to label_105dd7de0");
                  }
                }
                else {
                  v51 = (*((v27 as i64 + 9) as *mut u64) & 0xff00ff00ff00ff00) >> 8 | (*((v27 as i64 + 9) as *mut u64) & 0xff00ff00ff00ff) << 8;
                  v51 = (v51 & 0xffff0000ffff0000) >> 0x10 | (v51 & 0xffff0000ffff) << 0x10;
                  v50 = v51 >> 0x20 | v51 << 0x20;
                  v51 = (*v32 & 0xff00ff00ff00ff00) >> 8 | (*v32 & 0xff00ff00ff00ff) << 8;
                  v51 = (v51 & 0xffff0000ffff0000) >> 0x10 | (v51 & 0xffff0000ffff) << 0x10;
                  v51 = v51 >> 0x20 | v51 << 0x20;
                  if v50 != v51 { // branch-flip
// label_105dd7dd0:
                    v26 = 1;
                    if v50 < v51 {
                      v26 = -1;
                    }
                  }
                  else {
                    v51 = (*((v27 as i64 + 0x11) as *mut u64) & 0xff00ff00ff00ff00) >> 8 | (*((v27 as i64 + 0x11) as *mut u64) & 0xff00ff00ff00ff) << 8;
                    v51 = (v51 & 0xffff0000ffff0000) >> 0x10 | (v51 & 0xffff0000ffff) << 0x10;
                    v50 = v51 >> 0x20 | v51 << 0x20;
                    v51 = (*(&mut a2[1][1] as *mut u64) & 0xff00ff00ff00ff00) >> 8 | (*(&mut a2[1][1] as *mut u64) & 0xff00ff00ff00ff) << 8;
                    v51 = (v51 & 0xffff0000ffff0000) >> 0x10 | (v51 & 0xffff0000ffff) << 0x10;
                    v51 = v51 >> 0x20 | v51 << 0x20;
                    if v50 != v51 {
                      /* kuna: unstructured goto to label_105dd7dd0 */ panic!("kuna: unstructured goto to label_105dd7dd0");
                    }
                    v5 = (*((v27 as i64 + 0x19) as *mut u32) & 0xff00ff00) >> 8 | (*((v27 as i64 + 0x19) as *mut u32) & 0xff00ff) << 8;
                    v50 = (v5 >> 0x10 | v5 << 0x10) as u64;
                    v5 = (*(&mut a2[1][9] as *mut u32) & 0xff00ff00) >> 8 | (*(&mut a2[1][9] as *mut u32) & 0xff00ff) << 8;
                    v51 = (v5 >> 0x10 | v5 << 0x10) as u64;
                    if v50 != v51 {
                      /* kuna: unstructured goto to label_105dd7dd0 */ panic!("kuna: unstructured goto to label_105dd7dd0");
                    }
                    v26 = 0;
                  }
                  if v26 != 0 {
                    /* kuna: unstructured goto to label_105dd7de0 */ panic!("kuna: unstructured goto to label_105dd7de0");
                  }
                }
                v27 = &mut v27[4];
// label_105dd7e90:
                v51 = v43 + v34;
                if (!CARRY8(v43,v34) && (v51 <= v27[1])) {
                  v17._0_16_ = *a2;
                  v147._0_16_ = a2[1];
                  v130 = *((a0 as i64 + 0x280) as *mut i64) + 0x10;
                  v131 = 0;
                  v124 = 0x2;
                  v35 = __RINvMso_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB6_5BTreeNtNtCs3D23YHuNlAj_7deltadb13worktree_text26RetainedInsertionRunsEntryNtNtB8_9allocator12ArcAllocatorE12find_iterateKb1_NCINvB2_3getINtNtCs8Mbv00yxnRz_4core6option6OptionNtNtB11_5delta7DeltaIdEE0EB11_(0,&mut v16,v17);
                  if v35 != 0 { // branch-flip
                    if v43 != 0 {
                      v27 = (*((v35 + 0x20) as *mut i64) + 0x10) as *mut u64;
                      v36 = v27;
                      v50 = v34;
                      loop {
                        loop {
                          v38 = v36;
                          if v38 == &mut v27[*((v35 + 0x28) as *mut i64) * 3] {
                            /* kuna: unstructured goto to label_105dd8040 */ panic!("kuna: unstructured goto to label_105dd8040");
                          }
                          v41 = *v38;
                          v37 = v38[2] + v41;
                          if CARRY8(v38[2],v41) {
                            /* kuna: unstructured goto to label_105dd8040 */ panic!("kuna: unstructured goto to label_105dd8040");
                          }
                          v36 = &mut v38[3];
                          if !(v37 <= v50) {
                            break;
                          }
                        }
                        if v50 < v41 {
                          /* kuna: unstructured goto to label_105dd8040 */ panic!("kuna: unstructured goto to label_105dd8040");
                        }
                        v1 = v51;
                        if v37 <= v51 {
                          v1 = v37;
                        }
                        if (CARRY8(v38[1],v50 - v41) || (CARRY8(v38[1] + (v50 - v41),v1 - v50))) {
                          /* kuna: unstructured goto to label_105dd8040 */ panic!("kuna: unstructured goto to label_105dd8040");
                        }
                        v50 = v1;
                        if !(v37 < v51) {
                          break;
                        }
                      }
                    }
                  }
                  else if CARRY8(*v27,v51) {
                    /* kuna: unstructured goto to label_105dd8040 */ panic!("kuna: unstructured goto to label_105dd8040");
                  }
                  v30 = 0;
                  /* kuna: unstructured goto to label_105dd7f78 */ panic!("kuna: unstructured goto to label_105dd7f78");
                }
              }
              else {
// label_105dd7de0:
                v35 = *((a0 as i64 + 0x2d0) as *mut i64);
                if v35 != 0 {
                  v48 = *((a0 as i64 + 0x2d8) as *mut i64);
                  loop {
                    v50 = *((v35 + 0x21a) as *mut u16) as u64;
                    v27 = (v35 + 0x150) as *mut u64;
                    v52 = (v35 + 9) as *mut ();
                    v44 = v50 << 5;
                    v51 = 0xffffffffffffffff;
                    loop {
                      if v44 == 0 {
                        /* kuna: unstructured goto to label_105dd7e78 */ panic!("kuna: unstructured goto to label_105dd7e78");
                      }
                      v37 = *((v52 as i64 + -9) as *mut u64);
                      v29 = v37 < v53;
                      if v53 < v37 {
                        v29 = 0xff;
                      }
                      if (v53 == v37 && (v29 = v3 - *((v52 as i64 + -1) as *mut u8), v29 == b'\0')) {
                        v26 = memcmp(v32,v52,v46);
                        v29 = 0 < v26;
                        if v26 <= -1 {
                          v29 = 0xff;
                        }
                      }
                      v52 = (v52 as i64 + 0x20) as *mut ();
                      v27 = &mut v27[2];
                      v51 += 1;
                      v44 -= 0x20;
                      if !(v29 == 0x1) {
                        break;
                      }
                    }
                    v50 = v51;
                    if v29 == b'\0' {
                      break;
                    }
// label_105dd7e78:
                    if v48 == 0 {
                      /* kuna: unstructured goto to label_105dd8040 */ panic!("kuna: unstructured goto to label_105dd8040");
                    }
                    v35 = *((v35 + v50 * 8 + 0x220) as *mut i64);
                    v48 -= 1;
                  }
                  /* kuna: unstructured goto to label_105dd7e90 */ panic!("kuna: unstructured goto to label_105dd7e90");
                }
              }
// label_105dd8040:
              __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
              v96 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x120,8) as *mut u64;
              if v96 == core::ptr::null_mut__ {
                __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x120);
              }
              *v96 = 0;
              v96[2] = 0;
              v96[5] = 0;
              v96[0xb] = 0;
              v96[0xc] = 8;
              v96[0xd] = 0;
              *(&mut v96[0xf] as *mut u8) = 2;
              *(&mut v96[0x18] as *mut u8) = 2;
              *(&mut v96[0x1e] as *mut u8) = 2;
              v96[0x1f] = 0;
              v96[0x20] = 0;
              *(&mut v96[0x21] as *mut u8) = 0;
              v54 = *a1;
              v91 = SUB164(v54,0xc);
              v90 = SUB164(v54,8);
              v89 = SUB168(v54,0);
              v93 = ((*(a1[1] as *mut u64) as u64) >> 8) as [u8; 7];
              v92 = *(a1[1] as *mut u64) as u8;
              v95 = ((*(&mut a1[1][8] as *mut u64) as u64) >> 8) as [u8; 7];
              v94 = *(&mut a1[1][8] as *mut u64) as u8;
              v97 = 4;
              v49 = v20 as *mut [u8; 16];
              v28 = v96;
            }
            else {
              v17._0_8_ = CONCAT71(v125,v124);
              v46 = *(*a1 as *mut u64);
              v30 = *((*a1 as i64 + 8) as *mut u8);
              __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
              v96 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x120,8) as *mut u64;
              if v96 == core::ptr::null_mut__ {
                __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x120);
              }
              *v96 = 0;
              v96[2] = 0;
              v96[5] = 0;
              v96[0xb] = 0;
              v96[0xc] = 8;
              v96[0xd] = 0;
              *(&mut v96[0xf] as *mut u8) = 2;
              *(&mut v96[0x18] as *mut u8) = 2;
              *(&mut v96[0x1e] as *mut u8) = 2;
              v96[0x1f] = 0;
              v96[0x20] = 0;
              *(&mut v96[0x21] as *mut u8) = 0;
              __RNvXs4_NtCs6SvTSpOxgPN_6anyhow5errorNtB7_5ErrorNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(v17);
              v54 = *((*a1 as i64 + 9) as *mut [u8; 16]);
              v93 = SUB167(v54,8);
              v92 = SUB161(v54,7);
              v91 = SUB164(v54,3);
              v90._1_3_ = SUB163(v54,0);
              v90 = CONCAT31(v90._1_3_,v30);
              v95 = ((*(&mut a1[1][8] as *mut u64) as u64) >> 8) as [u8; 7];
              v94 = *(&mut a1[1][8] as *mut u64) as u8;
              v98 = 0;
              v97 = 4;
              v49 = v20 as *mut [u8; 16];
              v89 = v46;
              v28 = v96;
            }
            /* kuna: unstructured goto to label_105dd8394 */ panic!("kuna: unstructured goto to label_105dd8394");
          }
          if v4 & 1 == 0 {
            /* kuna: unstructured goto to label_105dd8294 */ panic!("kuna: unstructured goto to label_105dd8294");
          }
          if !(v47 == 0 && v43 == 0) {
            v142._0_16_ = *(&mut v42[1] as *mut [u8; 16]);
            v144 = SUB168(*(&mut v42[3] as *mut [u8; 16]),8);
            v143 = SUB168(*(&mut v42[3] as *mut [u8; 16]),0);
            v145._1_3_ = *((v42 as i64 + 0x29) as *mut u32) as [u8; 3];
            v145 = CONCAT31(v145._1_3_,1);
            v146 = *((v42 as i64 + 0x2c) as *mut u32);
            v35 = *((a0 as i64 + 0x138) as *mut i64);
            v22 = v34; // branch-flip
            if *((a0 as i64 + 0x120) as *mut i64) != 0 {
              if v35 != 0 {
                /* kuna: unstructured goto to label_105dd84e8 */ panic!("kuna: unstructured goto to label_105dd84e8");
              }
              v16 = 0;
              v35 = a0 as i64 + 0x120;
            }
            else {
              v16 = 1;
              if v35 == 0 {
                v16 = 2;
              }
            }
            v128 = 0;
            v127 = (((a0 as i64 + 0x118) as u64) >> 8) as [u8; 7];
            v10 = v127;
            v126 = (a0 as i64 + 0x118) as u8;
            v9 = v126;
            v125 = ((v35 as u64) >> 8) as [u8; 7];
            v124 = v35 as u8;
            v17._8_8_ = v142._0_8_;
            v17._0_8_ = v34;
            v147._8_8_ = v143;
            v147._0_8_ = v142._8_8_;
            v8._8_4_ = v145;
            v8._0_8_ = v144;
            v8._12_4_ = v146;
            __RNvMs6_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB5_13FragmentIndexNtNtB7_5delta7DeltaIdNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE29seek_to_fragment_at_or_beforeB7_(v18,a0 as i64 + 0x118,&mut v16,v17);
            if v149 != 0x2 {
              __RNvMs6_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB5_13FragmentIndexNtNtB7_5delta7DeltaIdNtNtB7_7storage16StorageAllocatorE25direct_extent_from_cursorB7_(v21,&mut v16,&mut v22);
              if v47 & 1 != 0 { // branch-flip
                if v21[0] != 2 {
                  v25 = v140 < v47;
                  if v140 == v47 {
                    v25 = v47 == 0 && v141 < v43;
                  }
                  v51 = v141;
                  if !v25 {
                    v51 = v43;
                  }
                  v30 = 1;
                  if (v140 & 1 != 0 || (!v25)) {
                    /* kuna: unstructured goto to label_105dd7f78 */ panic!("kuna: unstructured goto to label_105dd7f78");
                  }
                  if v51 == 0 {
                    /* kuna: unstructured goto to label_105dd8294 */ panic!("kuna: unstructured goto to label_105dd8294");
                  }
                  v50 = v51 + v34;
                  if !CARRY8(v51,v34) {
                    loop {
                      v142._8_8_ = v137;
                      v142._0_8_ = v136;
                      v144 = v139;
                      v143 = v138;
                      v145._1_3_ = v134 as [u8; 3];
                      v145 = CONCAT31(v145._1_3_,1);
                      v146 = CONCAT31(v135,v134._3_1_);
                      v35 = *((a0 as i64 + 0x138) as *mut i64);
                      v22 = v50; // branch-flip
                      if *((a0 as i64 + 0x120) as *mut i64) != 0 {
                        if v35 != 0 {
                          /* kuna: unstructured goto to label_105dd84e8 */ panic!("kuna: unstructured goto to label_105dd84e8");
                        }
                        v16 = 0;
                        v35 = a0 as i64 + 0x120;
                      }
                      else {
                        v16 = 1;
                        if v35 == 0 {
                          v16 = 2;
                        }
                      }
                      v128 = 0;
                      v125 = ((v35 as u64) >> 8) as [u8; 7];
                      v124 = v35 as u8;
                      v17._8_8_ = v136;
                      v17._0_8_ = v50;
                      v147._8_8_ = v138;
                      v147._0_8_ = v137;
                      v8._8_4_ = v145;
                      v8._0_8_ = v139;
                      v8._12_4_ = v146;
                      v126 = v9;
                      v127 = v10;
                      __RNvMs6_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB5_13FragmentIndexNtNtB7_5delta7DeltaIdNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE29seek_to_fragment_at_or_beforeB7_(v18,a0 as i64 + 0x118,&mut v16,v17);
                      if (v149 == 0x2 || (__RNvMs6_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB5_13FragmentIndexNtNtB7_5delta7DeltaIdNtNtB7_7storage16StorageAllocatorE25direct_extent_from_cursorB7_(v21,&mut v16,&mut v22), v21[0] == 2)) {
                        /* kuna: unstructured goto to label_105dd8304 */ panic!("kuna: unstructured goto to label_105dd8304");
                      }
                      if v140 != 0 {
                        break;
                      }
                      if v141 == 0 {
                        /* kuna: unstructured goto to label_105dd8294 */ panic!("kuna: unstructured goto to label_105dd8294");
                      }
                      v25 = CARRY8(v141,v50);
                      v50 = v141 + v50;
                      if v25 {
                        /* kuna: unstructured goto to label_105dd8500 */ panic!("kuna: unstructured goto to label_105dd8500");
                      }
                    }
                    /* kuna: unstructured goto to label_105dd77d8 */ panic!("kuna: unstructured goto to label_105dd77d8");
                  }
                  /* kuna: unstructured goto to label_105dd8500 */ panic!("kuna: unstructured goto to label_105dd8500");
                }
              }
              else if v21[0] != 2 {
                v25 = v140 < v47;
                if v140 == v47 {
                  v25 = v47 == 0 && v141 < v43;
                }
                v51 = v43;
                if (v25 && (v51 = v141, v140 & 1 != 0)) {
                  /* kuna: unstructured goto to label_105dd77d8 */ panic!("kuna: unstructured goto to label_105dd77d8");
                }
                if v51 == 0 {
                  /* kuna: unstructured goto to label_105dd8294 */ panic!("kuna: unstructured goto to label_105dd8294");
                }
                v50 = v51 + v34;
                if CARRY8(v51,v34) {
                  /* kuna: unstructured goto to label_105dd8500 */ panic!("kuna: unstructured goto to label_105dd8500");
                }
                v51 = v43 - v51;
                if v51 != 0 {
                  loop {
                    v142._8_8_ = v137;
                    v142._0_8_ = v136;
                    v144 = v139;
                    v143 = v138;
                    v145._1_3_ = v134 as [u8; 3];
                    v145 = CONCAT31(v145._1_3_,1);
                    v146 = CONCAT31(v135,v134._3_1_);
                    v35 = *((a0 as i64 + 0x138) as *mut i64);
                    v22 = v50; // branch-flip
                    if *((a0 as i64 + 0x120) as *mut i64) != 0 {
                      if v35 != 0 {
                        /* kuna: unstructured goto to label_105dd84e8 */ panic!("kuna: unstructured goto to label_105dd84e8");
                      }
                      v16 = 0;
                      v35 = a0 as i64 + 0x120;
                    }
                    else {
                      v16 = 1;
                      if v35 == 0 {
                        v16 = 2;
                      }
                    }
                    v128 = 0;
                    v125 = ((v35 as u64) >> 8) as [u8; 7];
                    v124 = v35 as u8;
                    v17._8_8_ = v136;
                    v17._0_8_ = v50;
                    v147._8_8_ = v138;
                    v147._0_8_ = v137;
                    v8._8_4_ = v145;
                    v8._0_8_ = v139;
                    v8._12_4_ = v146;
                    v126 = v9;
                    v127 = v10;
                    __RNvMs6_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB5_13FragmentIndexNtNtB7_5delta7DeltaIdNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE29seek_to_fragment_at_or_beforeB7_(v18,a0 as i64 + 0x118,&mut v16,v17);
                    if (v149 == 0x2 || (__RNvMs6_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB5_13FragmentIndexNtNtB7_5delta7DeltaIdNtNtB7_7storage16StorageAllocatorE25direct_extent_from_cursorB7_(v21,&mut v16,&mut v22), v21[0] == 2)) {
                      /* kuna: unstructured goto to label_105dd8304 */ panic!("kuna: unstructured goto to label_105dd8304");
                    }
                    v37 = v51;
                    if (v140 == 0 && ((v141 < v51 && (v37 = v141, v141 == 0)))) {
                      /* kuna: unstructured goto to label_105dd8294 */ panic!("kuna: unstructured goto to label_105dd8294");
                    }
                    v25 = CARRY8(v37,v50);
                    v50 = v37 + v50;
                    if v25 {
                      /* kuna: unstructured goto to label_105dd8500 */ panic!("kuna: unstructured goto to label_105dd8500");
                    }
                    v30 = 1;
                    v51 -= v37;
                    if !(v51 != 0) {
                      break;
                    }
                  }
                  /* kuna: unstructured goto to label_105dd7f78 */ panic!("kuna: unstructured goto to label_105dd7f78");
                }
                /* kuna: unstructured goto to label_105dd77d8 */ panic!("kuna: unstructured goto to label_105dd77d8");
              }
            }
// label_105dd8304:
            v46 = *(*a1 as *mut u64);
            v30 = *((*a1 as i64 + 8) as *mut u8);
            v45 = *(a1[1] as *mut u64);
            v2 = *(&mut a1[1][8] as *mut u64);
            __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
            v28 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x120,8) as *mut u64;
            if v28 == core::ptr::null_mut__ {
              __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x120);
            }
            *v28 = 0;
            v28[2] = 0;
            v28[5] = 0;
            v28[0xb] = 0;
            v28[0xc] = 8;
            v28[0xd] = 0;
            *(&mut v28[0xf] as *mut u8) = 2;
            *(&mut v28[0x18] as *mut u8) = 2;
            *(&mut v28[0x1e] as *mut u8) = 2;
            v28[0x1f] = 0;
            v28[0x20] = 0;
            *(&mut v28[0x21] as *mut u8) = 0;
            v91 = *((*a1 as i64 + 0xc) as *mut u32);
            v90 = CONCAT31(*((*a1 as i64 + 9) as *mut u32) as [u8; 3],v30);
            v93 = ((v45 as u64) >> 8) as [u8; 7];
            v92 = v45 as u8;
            v95 = ((v2 as u64) >> 8) as [u8; 7];
            v94 = v2 as u8;
            v96 = v28;
            v98 = 0;
            v89 = v46;
            /* kuna: unstructured goto to label_105dd8394 */ panic!("kuna: unstructured goto to label_105dd8394");
          }
// label_105dd77d8:
          v30 = 1;
// label_105dd7f78:
          v125 = (v136 >> 8) as [u8; 7];
          v124 = v136 as u8;
          v127 = (v137 >> 8) as [u8; 7];
          v126 = v137 as u8;
          v130 = v139;
          v129 = (v138 >> 0x20) as u32;
          v128 = v138 as u32;
          v131._0_5_ = CONCAT41(v134,v30);
          v131 = CONCAT44(CONCAT31(v135,v134._3_1_),v131 as u32);
          v16 = v34;
          if __RNvNtNtCs3D23YHuNlAj_7deltadb13worktree_text18content_projection19append_content_span(&mut v23,&mut v16,v47,v43) & 1 != 0 {
            /* kuna: unstructured goto to label_105dd8294 */ panic!("kuna: unstructured goto to label_105dd8294");
          }
          v42 = &mut v42[8];
          if v42 == &mut v57[v39 * 8] {
            /* kuna: unstructured goto to label_105dd7fd4 */ panic!("kuna: unstructured goto to label_105dd7fd4");
          }
          /* kuna: unstructured goto to label_105dd7704 */ panic!("kuna: unstructured goto to label_105dd7704");
        }
// label_105dd7fd4:
        v49 = v20 as *mut [u8; 16];
        if v56 != 0 {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v57,v56 << 6,8);
        }
        v125 = ((v132 as u64) >> 8) as [u8; 7];
        v124 = v132 as u8;
        v16 = v23;
        v127 = ((v133 as u64) >> 8) as [u8; 7];
        v126 = v133 as u8;
        __RINvMs6_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB6_13FragmentIndexNtNtB8_5delta7DeltaIdNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE22from_visible_fragmentsINtNtCshxvaOLs88l5_5alloc3vec3VecTINtB6_10FragmentIdB15_ENtB6_6LengthEEEB8_(&mut v19,&mut v16);
        /* kuna: unstructured goto to label_105dd80dc */ panic!("kuna: unstructured goto to label_105dd80dc");
      }
      v45 = v18._8_8_;
      if v148._0_8_ != 0 {
        v39 = 0;
        v33 = v148._0_8_;
        loop {
          v49 = v18._8_8_ as *mut [u8; 16];
          if (((*((v18._8_8_ + 0x20) as *mut [u8; 16]))[v39 + 8] != *((v89 + v39 + 0x28) as *mut u8) || (*(&mut (v18._8_8_ as *mut u8)[v39 + 8] as *mut i64) != *((v89 + v39 + 8) as *mut i64))) || ((*((v18._8_8_ + 0x10) as *mut [u8; 16]))[v39] != *((v89 + v39 + 0x10) as *mut u8))) {
            /* kuna: unstructured goto to label_105dd75f0 */ panic!("kuna: unstructured goto to label_105dd75f0");
          }
          if (*((v18._8_8_ + 0x10) as *mut [u8; 16]))[v39] != b'\0' { // branch-flip
            if *(&mut (*((v18._8_8_ + 0x10) as *mut [u8; 16]))[v39 + 9] as *mut i64) != *((v89 + v39 + 0x19) as *mut i64) || *(&mut (*((v18._8_8_ + 0x10) as *mut [u8; 16]))[v39 + 1] as *mut i64) != *((v89 + v39 + 0x11) as *mut i64) {
              /* kuna: unstructured goto to label_105dd75f0 */ panic!("kuna: unstructured goto to label_105dd75f0");
            }
          }
          else {
            v35 = v89 + v39;
            if (*(&mut (*((v18._8_8_ + 0x10) as *mut [u8; 16]))[v39 + 1] as *mut i64) != *((v35 + 0x11) as *mut i64) || *(&mut (*((v18._8_8_ + 0x10) as *mut [u8; 16]))[v39 + 9] as *mut i64) != *((v35 + 0x19) as *mut i64)) || *(&mut (*((v18._8_8_ + 0x20) as *mut [u8; 16]))[v39 + 1] as *mut i32) != *((v35 + 0x21) as *mut i32) {
              /* kuna: unstructured goto to label_105dd75f0 */ panic!("kuna: unstructured goto to label_105dd75f0");
            }
          }
          if *(&mut (v18._8_8_ as *mut u8)[v39] as *mut i64) != *((v89 + v39) as *mut i64) {
            /* kuna: unstructured goto to label_105dd75f0 */ panic!("kuna: unstructured goto to label_105dd75f0");
          }
          if (*(&mut (*((v18._8_8_ + 0x30) as *mut [u8; 16]))[v39] as *mut i64) != *((v89 + v39 + 0x30) as *mut i64) || ((*(&mut (*((v18._8_8_ + 0x30) as *mut [u8; 16]))[v39] as *mut i64) == 0 && (*(&mut (*((v18._8_8_ + 0x30) as *mut [u8; 16]))[v39 + 8] as *mut i64) != *((v89 + v39 + 0x38) as *mut i64))))) {
            /* kuna: unstructured goto to label_105dd75f0 */ panic!("kuna: unstructured goto to label_105dd75f0");
          }
          v39 += 0x40;
          v33 -= 1;
          if !(v33 != 0) {
            break;
          }
        }
      }
      if v19 != 0 {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v89,v19 << 6,8);
      }
      if v18._0_8_ != 0 {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v45,v18._0_8_ << 6,8);
      }
    }
    memcpy(&mut v16,v11,0x328);
    __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtCs3D23YHuNlAj_7deltadb14fragment_index13FragmentIndexNtNtBG_5delta7DeltaIdNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorEEBG_(a0);
    __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtCs3D23YHuNlAj_7deltadb14fragment_index13FragmentIndexNtNtBG_5delta7DeltaIdNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorEEBG_(a0 as i64 + 0x118);
    __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtCs3D23YHuNlAj_7deltadb13worktree_text14InsertionStoreNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorEEBG_(a0 as i64 + 0x230);
    if *((a0 as i64 + 0x2e8) as *mut i64) != 0 {
      __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtCs3D23YHuNlAj_7deltadb4rope4RopeNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorEEBG_(a0 as i64 + 0x2e8);
    }
    memcpy(a0,&mut v16,0x328);
    v45 = 0;
  }
  else {
    v45 = 0;
// label_105dd7418:
    __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtCs3D23YHuNlAj_7deltadb14fragment_index13FragmentIndexNtNtBG_5delta7DeltaIdNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorEEBG_(v11);
    __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtCs3D23YHuNlAj_7deltadb14fragment_index13FragmentIndexNtNtBG_5delta7DeltaIdNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorEEBG_(&mut v13);
    __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtCs3D23YHuNlAj_7deltadb13worktree_text14InsertionStoreNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorEEBG_(v14);
    if v15[0] != 0 {
      __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtCs3D23YHuNlAj_7deltadb4rope4RopeNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorEEBG_(v15);
    }
  }
  return v45;
}