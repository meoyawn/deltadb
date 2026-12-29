// Kuna 1.906 unsafe Rust pseudocode, not original or necessarily buildable source.
// Binary SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// Address: 0x105dd4928
// Symbol: __RNvMsf_NtCs3D23YHuNlAj_7deltadb13worktree_textINtB5_16WorktreeTextFileNtNtB7_7storage16StorageAllocatorE24supersede_foreign_deltasB7_
// Demangled: <deltadb::worktree_text::WorktreeTextFile<deltadb::storage::StorageAllocator>>::supersede_foreign_deltas

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMsf_NtCs3D23YHuNlAj_7deltadb13worktree_textINtB5_16WorktreeTextFileNtNtB7_7storage16StorageAllocatorE24supersede_foreign_deltasB7_(mut a0: *mut (), mut a1: *mut [u8; 16], mut a2: *mut [u8; 16]) -> u64
{
  let mut v1: u64; // x10 | x11 | x12 | x20
  let mut v2: u64; // stack - 0x758 | x22
  let mut v3: u8; // w10 | w24
  let mut v4: u8; // stack - 0xb4c | w8
  let mut v5: u32; // tmp
  let mut v6: [u8; 16]; // d1 | q1 | stack - 0x757 | stack - 0x758 | stack - 0x75f | stack - 0x760 | stack - 0x7a0
  let mut v7: [u8; 16]; // q0 | q2 | stack - 0x747 | stack - 0x748 | stack - 0x790
  let mut v8: [u8; 16]; // q0 | stack - 0x1a0 | stack - 0x1c4 | stack - 0x1c8 | stack - 0x1d0 | stack - 0x218 | w8
  let mut v9: u8; // stack - 0x570
  let mut v10: [u8; 7]; // stack - 0x56f
  let mut v11: *mut u64; // stack - 0x750 | x0 | x22
  let mut v12: [u8; 8]; // stack - 0xad8
  let mut v13: [i64; 3]; // stack - 0xad0 | x8 | x9
  let mut v14: u64; // d0 | stack - 0x1c0 | stack - 0x1f0 | stack - 0x250 | stack - 0x580 | stack - 0x770 | stack - 0xaf8 | stack - 0xb28 | x10 | x8 | x9
  let mut v15: [u8; 16]; // d0 | q0 | stack - 0x1b8 | stack - 0x1c0 | stack - 0x1e8 | stack - 0x1f0 | stack - 0x230 | stack - 0x580 | stack - 0xaf8 | x0 | x10 | x20 | x27 | x8 | x9
  let mut v16: [u8; 16]; // q0 | stack - 0xa0 | x21 | x8
  let mut v17: i64; // stack - 0x778 | x20 | x8
  let mut v18: [u8; 224]; // stack - 0x660
  let mut v19: [i64; 2]; // stack - 0x210 | x8
  let mut v20: u64; // d0 | stack - 0x1c0 | stack - 0x1f0 | stack - 0x580 | stack - 0xaf8 | x10 | x20 | x27 | x8 | x9
  let mut v21: u64; // stack - 0x250 | x8
  let mut v22: i64; // stack - 0x778 | stack - 0x9c0 | x20
  let mut v23: [i64; 8]; // stack - 0x7f0 | x8
  let mut v24: u64; // d0 | stack - 0x580 | stack - 0x770 | stack - 0x7b0 | x19 | x8
  let mut v25: bool; // cy | tmpcy | tmpzr | w10 | zr
  let mut v26: i32; // w0 | w8
  let mut v27: *mut u64; // x0 | x20 | x25 | x8
  let mut v28: u64; // stack - 0xb10 | x2 | x20
  let mut v29: u8; // w8
  let mut v30: u8; // stack - 0x558 | stack - 0x768 | w20 | w8
  let mut v31: *mut i64; // stack - 0x578 | stack - 0xab8 | x10 | x20 | x8
  let mut v32: *mut u64; // stack - 0xae0 | x0 | x10 | x15 | x8
  let mut v33: i64; // stack - 0x90 | stack - 0xb48 | x10 | x12 | x8
  let mut v34: u64; // stack - 0xaf0 | x11 | x3 | x8 | x9
  let mut v35: i64; // stack - 0x578 | x0 | x10 | x12 | x22 | x25 | x8
  let mut v36: *mut u64; // x20 | x8
  let mut v37: u64; // stack - 0x1f8 | x11 | x25 | x8 | x9
  let mut v38: *mut u64; // x8
  let mut v39: i64; // stack - 0x778 | x20 | x8 | x9
  let mut v40: u64; // stack - 0xb40 | x11 | x9
  let mut v41: u64; // d0 | stack - 0x1c0 | stack - 0x1f0 | stack - 0x580 | stack - 0xaf8 | x10 | x8 | x9
  let mut v42: u64; // x12
  let mut v43: *mut u64; // stack - 0xb18 | stack - 0xb20 | x16 | x8
  let mut v44: i64; // x19
  let mut v45: u64; // d0 | stack - 0x760 | stack - 0x767 | stack - 0x98 | x0 | x19 | x21
  let mut v46: u64; // stack - 0x770 | stack - 0xae8 | x19 | x2 | x8
  let mut v47: i64; // x11 | x20 | x22
  let mut v48: u64; // x21
  let mut v49: *mut [u8; 16]; // x22
  let mut v50: u64; // stack - 0x1f8 | stack - 0xaf0 | x11 | x20 | x23 | x25 | x3 | x8 | x9
  let mut v51: *mut (); // x27
  let mut v52: u64; // d0 | stack - 0x1c0 | stack - 0x1f0 | stack - 0x580 | stack - 0xaf8 | x10 | x11 | x12 | x20 | x23 | x27 | x28 | x8 | x9
  let mut v53: [u8; 16]; // q0 | stack - 0x570 | stack - 0x767 | stack - 0x770
  let mut v54: u64; // stack - 0x580 | stack - 0xb28 | x8
  let mut v55: *mut u64; // stack - 0xb18 | x16 | x8
  let mut v56: *mut i64; // stack - 0x578 | stack - 0xab8 | x20 | x8 | x9
  let mut v57: u64; // d0 | stack - 0x7b0 | stack - 0x9b8
  let mut v58: u64; // q0 | stack - 0x7a8 | stack - 0x9b0
  let mut v59: u64; // d1 | stack - 0x7a0 | stack - 0x9a8
  let mut v60: u64; // q1 | stack - 0x798 | stack - 0x9a0
  let mut v61: [u8; 16]; // q2 | stack - 0x790 | stack - 0x998
  let mut v62: [u8; 16]; // q1 | stack - 0x988
  let mut v63: [u8; 16]; // q3 | stack - 0x978
  let mut v64: [u8; 16]; // q0 | stack - 0x968
  let mut v65: u64; // d2 | stack - 0x958
  let mut v66: u64; // q2 | stack - 0x950
  let mut v67: u64; // d3 | stack - 0x948
  let mut v68: u64; // q3 | stack - 0x940
  let mut v69: [u8; 16]; // q4 | stack - 0x938
  let mut v70: u64; // d1 | stack - 0x928
  let mut v71: u64; // q1 | stack - 0x920
  let mut v72: u64; // d2 | stack - 0x918
  let mut v73: u64; // q2 | stack - 0x910
  let mut v74: u64; // d3 | stack - 0x908
  let mut v75: u64; // q3 | stack - 0x900
  let mut v76: u64; // d4 | stack - 0x8f8
  let mut v77: u64; // q4 | stack - 0x8f0
  let mut v78: u64; // d0 | stack - 0x8e8
  let mut v79: u64; // q0 | stack - 0x8e0
  let mut v80: u64; // d1 | stack - 0x8d8
  let mut v81: u64; // q1 | stack - 0x8d0
  let mut v82: u64; // d2 | stack - 0x8c8
  let mut v83: u64; // q2 | stack - 0x8c0
  let mut v84: u64; // d3 | stack - 0x8b8
  let mut v85: u64; // q3 | stack - 0x8b0
  let mut v86: u64; // q0 | stack - 0x7a8
  let mut v87: u64; // d0 | stack - 0x580 | stack - 0x770 | x0 | x19 | x8
  let mut v88: u32; // stack - 0x767 | stack - 0x768
  let mut v89: u32; // stack - 0x764 | w8
  let mut v90: u8; // stack - 0x760
  let mut v91: [u8; 7]; // stack - 0x75f
  let mut v92: u8; // stack - 0x758
  let mut v93: [u8; 7]; // stack - 0x757
  let mut v94: *mut u64; // stack - 0x750 | x0 | x22
  let mut v95: u8; // stack - 0x748
  let mut v96: [u8; 7]; // stack - 0x747
  let mut v97: u64; // d1 | stack - 0x740
  let mut v98: u64; // q1 | stack - 0x738
  let mut v99: [u8; 16]; // q2 | stack - 0x730
  let mut v100: u64; // d1 | stack - 0x720
  let mut v101: u64; // q1 | stack - 0x718
  let mut v102: u64; // d2 | stack - 0x710
  let mut v103: u64; // q2 | stack - 0x708
  let mut v104: u64; // d1 | stack - 0x700
  let mut v105: u64; // q1 | stack - 0x6f8
  let mut v106: u64; // d2 | stack - 0x6f0
  let mut v107: u64; // q2 | stack - 0x6e8
  let mut v108: u64; // d1 | stack - 0x6e0
  let mut v109: u64; // q1 | stack - 0x6d8
  let mut v110: u64; // d2 | stack - 0x6d0
  let mut v111: u64; // q2 | stack - 0x6c8
  let mut v112: u64; // d1 | stack - 0x6c0
  let mut v113: u64; // q1 | stack - 0x6b8
  let mut v114: u64; // d2 | stack - 0x6b0
  let mut v115: u64; // q2 | stack - 0x6a8
  let mut v116: u64; // d0 | stack - 0x6a0
  let mut v117: u64; // q0 | stack - 0x698
  let mut v118: u64; // d1 | stack - 0x690
  let mut v119: u64; // q1 | stack - 0x688
  let mut v120: [u8; 16]; // q0 | stack - 0x680
  let mut v121: [u8; 16]; // q1 | stack - 0x670
  let mut v122: u8; // stack - 0x578 | stack - 0x768 | w10 | w9
  let mut v123: [u8; 7]; // stack - 0x577
  let mut v124: u8; // stack - 0x570
  let mut v125: [u8; 7]; // stack - 0x56f
  let mut v126: u32; // stack - 0x568
  let mut v127: u32; // stack - 0x564
  let mut v128: u64; // q0 | stack - 0x218 | stack - 0x560 | x0
  let mut v129: u64; // stack - 0x558 | stack - 0x748 | x10
  let mut v130: u64; // stack - 0x248
  let mut v131: u64; // stack - 0x240 | stack - 0x570 | x8
  let mut v132: u32; // stack - 0x1c7 | stack - 0x238 | stack - 0x557 | w8
  let mut v133: [u8; 3]; // stack - 0x234
  let mut v134: u64; // d0 | q0 | stack - 0x1b8 | stack - 0x1e8 | stack - 0x230 | stack - 0x578
  let mut v135: u64; // d0 | q0 | stack - 0x1b0 | stack - 0x1e0 | stack - 0x228 | stack - 0x570
  let mut v136: u64; // d0 | q0 | stack - 0x1a8 | stack - 0x1d8 | stack - 0x220
  let mut v137: u64; // q0 | stack - 0x1d0 | stack - 0x218
  let mut v138: u64; // stack - 0x200 | x8 | x9
  let mut v139: u64; // stack - 0x1f8 | x8 | x9
  let mut v140: [u8; 16]; // d0 | q0 | stack - 0x1b0 | stack - 0x1b8 | stack - 0x1e0 | stack - 0x1e8 | stack - 0x228 | stack - 0x230
  let mut v141: u64; // q0 | stack - 0x1a8 | stack - 0x1d8 | stack - 0x220
  let mut v142: u64; // stack - 0x1d0 | stack - 0x218
  let mut v143: u32; // stack - 0x1c8
  let mut v144: u32; // stack - 0x1c4 | w8
  let mut v145: [u8; 16]; // d0 | q0 | q1 | stack - 0x1a8 | stack - 0x1b0 | stack - 0x1d8 | stack - 0x1e0 | stack - 0x220 | stack - 0x228
  let mut v146: [u8; 16]; // q1 | stack - 0x90 | x8
  let mut v147: u8; // stack - 0x78 | w8
  
  __RNvXsd_NtCs3D23YHuNlAj_7deltadb13worktree_textINtB5_16WorktreeTextFileNtNtB7_7storage16StorageAllocatorENtNtCs8Mbv00yxnRz_4core5clone5Clone5cloneB7_(v12);
  if __RNvMs6_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB5_13FragmentIndexNtNtB7_5delta7DeltaIdNtNtB7_7storage16StorageAllocatorE24supersede_foreign_deltasB7_(v12,a2) != 0 { // branch-flip
    if v13[0] != 0 { // branch-flip
      if v56 == core::ptr::null_mut__ {
        v14 = 0;
        v31 = v13;
        /* kuna: unstructured goto to label_105dd49b0 */ panic!("kuna: unstructured goto to label_105dd49b0");
      }
// label_105dd59fc:
      __RNvNtCs8Mbv00yxnRz_4core9panicking9panic_fmt(0x1091c1f18 as *mut u8,0x5b,0x10992fd68);
// label_105dd5a14:
      __RNCINvNtNtCs3D23YHuNlAj_7deltadb13worktree_text18content_projection20plan_content_changesNtNtB8_7storage16StorageAllocatorB1p_E0B8_(&mut v14,a1);
      v45 = *(&mut v49[0xe][9] as *mut u64);
      v90 = ((v45 as u64) >> 0x38) as u8;
      v89 = ((v45 as u64) >> 0x18) as u32;
      v88._1_3_ = v45 as [u8; 3];
      v92 = ((*(&mut v49[0xf][1] as *mut u64) as u64) >> 0x38) as u8;
      v91 = *(&mut v49[0xf][1] as *mut u64) as [u8; 7];
      v94 = SUB168(*(&mut v49[0xf][9] as *mut [u8; 16]),7);
      v93 = SUB167(*(&mut v49[0xf][9] as *mut [u8; 16]),0);
      v96 = ((v129 as u64) >> 8) as [u8; 7];
      v95 = v129 as u8;
      v88 = CONCAT31(v88._1_3_,v122);
      v87 = v14;
      v11 = v94;
// label_105dd59f4:
      v17 = 0;
      if v54 != 0 {
        v17 = 0;
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v55,v54 << 6,8);
        v11 = v94;
      }
      v94 = v11;
      if v21 != 0 {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v130,v21 << 6,8);
      }
// label_105dd5644:
      v39 = v17;
      v86 = CONCAT44(v89,v88);
      v6._1_7_ = v91;
      v6[0] = v90;
      v6[8] = v92;
      v6._9_7_ = v93;
      v24 = v87;
      v7[8] = v95;
      v7._0_8_ = v94 as u64;
      v7._9_7_ = v96;
      if v17 == 0 {
        v45 = __RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtNtCs3D23YHuNlAj_7deltadb13worktree_text22InvalidFragmentLineageE4fromB1n_(&mut v24);
        __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtCs3D23YHuNlAj_7deltadb13worktree_text16WorktreeTextFileNtNtBG_7storage16StorageAllocatorEEBG_(v12); // return-dupe
        return v45;
      }
      *(v49[10] as *mut u64) = v116;
      *(&mut v49[10][8] as *mut u64) = v117;
      *(v49[0xb] as *mut u64) = v118;
      *(&mut v49[0xb][8] as *mut u64) = v119;
      *(v49[6] as *mut u64) = v108;
      *(&mut v49[6][8] as *mut u64) = v109;
      *(v49[7] as *mut u64) = v110;
      *(&mut v49[7][8] as *mut u64) = v111;
      *(v49[8] as *mut u64) = v112;
      *(&mut v49[8][8] as *mut u64) = v113;
      *(v49[9] as *mut u64) = v114;
      *(&mut v49[9][8] as *mut u64) = v115;
      *(v49[2] as *mut u64) = v100;
      *(&mut v49[2][8] as *mut u64) = v101;
      *(v49[3] as *mut u64) = v102;
      *(&mut v49[3][8] as *mut u64) = v103;
      *(v49[4] as *mut u64) = v104;
      *(&mut v49[4][8] as *mut u64) = v105;
      *(v49[5] as *mut u64) = v106;
      *(&mut v49[5][8] as *mut u64) = v107;
      *(*v49 as *mut u64) = v97;
      *(&mut (*v49)[8] as *mut u64) = v98;
      v49[1] = v99._0_16_;
      v49[0xc] = v120._0_16_;
      v49[0xd] = v121._0_16_;
      __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtCs3D23YHuNlAj_7deltadb14fragment_index13FragmentIndexNtNtBG_5delta7DeltaIdNtNtBG_7storage16StorageAllocatorEEBG_(&mut v22);
      v57 = v24;
      v58 = v86;
      v59 = v6._0_8_;
      v60 = v6._8_8_;
      v78 = *(v49[10] as *mut u64);
      v79 = *(&mut v49[10][8] as *mut u64);
      v80 = *(v49[0xb] as *mut u64);
      v81 = *(&mut v49[0xb][8] as *mut u64);
      v82 = *(v49[0xc] as *mut u64);
      v83 = *(&mut v49[0xc][8] as *mut u64);
      v84 = *(v49[0xd] as *mut u64);
      v85 = *(&mut v49[0xd][8] as *mut u64);
      v70 = *(v49[6] as *mut u64);
      v71 = *(&mut v49[6][8] as *mut u64);
      v72 = *(v49[7] as *mut u64);
      v73 = *(&mut v49[7][8] as *mut u64);
      v74 = *(v49[8] as *mut u64);
      v75 = *(&mut v49[8][8] as *mut u64);
      v76 = *(v49[9] as *mut u64);
      v77 = *(&mut v49[9][8] as *mut u64);
      v64._0_16_ = v49[2];
      v65 = *(v49[3] as *mut u64);
      v66 = *(&mut v49[3][8] as *mut u64);
      v67 = *(v49[4] as *mut u64);
      v68 = *(&mut v49[4][8] as *mut u64);
      v69._0_16_ = v49[5];
      v62._0_16_ = *v49;
      v63._0_16_ = v49[1];
      v61._0_16_ = v7._0_16_;
      v22 = v39;
      if v23[0] != 0 {
        __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtCs3D23YHuNlAj_7deltadb4rope4RopeNtNtBG_7storage16StorageAllocatorEEBG_(v23);
      }
      v23[0] = 0;
    }
    else {
      v14 = 1;
      if v56 == core::ptr::null_mut__ {
        v14 = 2;
      }
      v31 = v56;
// label_105dd49b0:
      v126 = 0;
      v125 = ((v12 as u64) >> 8) as [u8; 7];
      v124 = SUB81(v12,0);
      v123 = ((v31 as u64) >> 8) as [u8; 7];
      v122 = v31 as u8;
      __RNvMsp_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_11BTreeCursorINtNtCs3D23YHuNlAj_7deltadb14fragment_index8FragmentNtNtB18_5delta7DeltaIdEuNtNtB18_7storage16StorageAllocatorE13seek_to_startB18_(&mut v14);
      memcpy(v15,&mut v14,0x120);
      __RNvXNtNtCshxvaOLs88l5_5alloc3vec14spec_from_iterINtB4_3VecTINtNtCs3D23YHuNlAj_7deltadb14fragment_index10FragmentIdNtNtB10_5delta7DeltaIdENtBY_6LengthEEINtB2_12SpecFromIterBU_INtNtNtNtCs8Mbv00yxnRz_4core4iter8adapters3map3MapINtNtB2R_6filter6FilterINtNtNtB2T_7sources7from_fn6FromFnNCNvMso_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB4D_5BTreeINtBY_8FragmentB1O_ENtNtB10_7storage16StorageAllocatorE4iter0ENCNvMs6_BY_INtBY_13FragmentIndexB1O_B5P_E17visible_fragments0ENCB6x_s_0EE9from_iterB10_(v16,v15);
      v31 = *((a0 as i64 + 0x20) as *mut *mut i64);
      if *((a0 as i64 + 8) as *mut i64) != 0 { // branch-flip
        if v31 != core::ptr::null_mut__ {
          /* kuna: unstructured goto to label_105dd59fc */ panic!("kuna: unstructured goto to label_105dd59fc");
        }
        v14 = 0;
        v31 = (a0 as i64 + 8) as *mut i64;
      }
      else {
        v14 = 1;
        if v31 == core::ptr::null_mut__ {
          v14 = 2;
        }
      }
      v126 = 0;
      v125 = ((a0 as u64) >> 8) as [u8; 7];
      v124 = SUB81(a0,0);
      v123 = ((v31 as u64) >> 8) as [u8; 7];
      v122 = v31 as u8;
      __RNvMsp_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_11BTreeCursorINtNtCs3D23YHuNlAj_7deltadb14fragment_index8FragmentNtNtB18_5delta7DeltaIdEuNtNtB18_7storage16StorageAllocatorE13seek_to_startB18_(&mut v14);
      memcpy(v15,&mut v14,0x120);
      __RNvXNtNtCshxvaOLs88l5_5alloc3vec14spec_from_iterINtB4_3VecTINtNtCs3D23YHuNlAj_7deltadb14fragment_index10FragmentIdNtNtB10_5delta7DeltaIdENtBY_6LengthEEINtB2_12SpecFromIterBU_INtNtNtNtCs8Mbv00yxnRz_4core4iter8adapters3map3MapINtNtB2R_6filter6FilterINtNtNtB2T_7sources7from_fn6FromFnNCNvMso_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB4D_5BTreeINtBY_8FragmentB1O_ENtNtB10_7storage16StorageAllocatorE4iter0ENCNvMs6_BY_INtBY_13FragmentIndexB1O_B5P_E17visible_fragments0ENCB6x_s_0EE9from_iterB10_(&mut v17,v15);
      if v146._0_8_ != CONCAT44(v89,v88) {
// label_105dd4b50:
        if v17 != 0 {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v87,v17 << 6,8);
        }
        if v16._0_8_ != 0 {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v16._8_8_,v16._0_8_ << 6,8);
        }
        v21 = 0;
        v130 = 8;
        v131 = 0;
        if v13[0] != 0 { // branch-flip
          if v56 != core::ptr::null_mut__ {
            /* kuna: unstructured goto to label_105dd59fc */ panic!("kuna: unstructured goto to label_105dd59fc");
          }
          v14 = 0;
          v56 = v13;
        }
        else {
          v14 = 1;
          if v56 == core::ptr::null_mut__ {
            v14 = 2;
          }
        }
        v126 = 0;
        v125 = ((v12 as u64) >> 8) as [u8; 7];
        v124 = SUB81(v12,0);
        v123 = ((v56 as u64) >> 8) as [u8; 7];
        v122 = v56 as u8;
        __RNvMsp_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_11BTreeCursorINtNtCs3D23YHuNlAj_7deltadb14fragment_index8FragmentNtNtB18_5delta7DeltaIdEuNtNtB18_7storage16StorageAllocatorE13seek_to_startB18_(&mut v14);
        memcpy(v15,&mut v14,0x120);
        __RNvXNtNtCshxvaOLs88l5_5alloc3vec14spec_from_iterINtB4_3VecTINtNtCs3D23YHuNlAj_7deltadb14fragment_index10FragmentIdNtNtB10_5delta7DeltaIdENtBY_6LengthEEINtB2_12SpecFromIterBU_INtNtNtNtCs8Mbv00yxnRz_4core4iter8adapters3map3MapINtNtB2R_6filter6FilterINtNtNtB2T_7sources7from_fn6FromFnNCNvMso_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB4D_5BTreeINtBY_8FragmentB1O_ENtNtB10_7storage16StorageAllocatorE4iter0ENCNvMs6_BY_INtBY_13FragmentIndexB1O_B5P_E17visible_fragments0ENCB6x_s_0EE9from_iterB10_(&mut v14,v15);
        v54 = v14;
        v55 = CONCAT71(v123,v122) as *mut u64;
        v39 = CONCAT71(v125,v124);
        if v39 != 0 {
          v48 = *(*a2 as *mut u64);
          v3 = *((*a2 as i64 + 8) as *mut u8);
          v32 = (*a2 as i64 + 9) as *mut u64;
          v40 = *v32;
          v33 = *(&mut a2[1][1] as *mut i64);
          v4 = *((a0 as i64 + 0x310) as *mut u8);
          v46 = 0x10;
          if v3 == b'\0' {
            v46 = 0x14;
          }
          v43 = v55;
          loop {
            v49 = v18 as *mut [u8; 16];
            v28 = v43[6];
            if v28 == 2 {
              break;
            }
            v41 = *v43;
            v34 = v43[7];
            v134 = v43[1];
            v135 = v43[2];
            v136 = v43[3];
            v137 = v43[4];
            v133 = ((*((v43 as i64 + 0x2c) as *mut u32) as u32) >> 8) as [u8; 3];
            v132._0_3_ = *((v43 as i64 + 0x29) as *mut u32) as [u8; 3];
            v132._3_1_ = *((v43 as i64 + 0x2c) as *mut u32) as u8;
            v14 = v43[1];
            v123 = (v43[2] >> 8) as [u8; 7];
            v122 = v43[2] as u8;
            v53 = *(&mut v43[3] as *mut [u8; 16]);
            v127 = SUB164(v53,0xc);
            v126 = SUB164(v53,8);
            v125 = SUB167(v53,1);
            v124 = SUB161(v53,0);
            if (v14 != v48 || (v122 != v3)) {
// label_105dd57dc:
              __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
              v94 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x120,8) as *mut u64;
              if v94 == core::ptr::null_mut__ {
                __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x120); // return-dupe, warn: funcboundflow: fall-through reached the next function entry; truncating flow here
              }
              *v94 = 0;
              v94[2] = 0;
              v94[5] = 0;
              v94[0xb] = 0;
              v94[0xc] = 8;
              v94[0xd] = 0;
              *(&mut v94[0xf] as *mut u8) = 2;
              *(&mut v94[0x18] as *mut u8) = 2;
              *(&mut v94[0x1e] as *mut u8) = 2;
              v94[0x1f] = 0;
              v94[0x20] = 0;
              *(&mut v94[0x21] as *mut u8) = 0;
              v53 = *a1;
              v89 = SUB164(v53,0xc);
              v88 = SUB164(v53,8);
              v87 = SUB168(v53,0);
              v91 = ((*(a1[1] as *mut u64) as u64) >> 8) as [u8; 7];
              v90 = *(a1[1] as *mut u64) as u8;
              v93 = ((*(&mut a1[1][8] as *mut u64) as u64) >> 8) as [u8; 7];
              v92 = *(&mut a1[1][8] as *mut u64) as u8;
// label_105dd59f4:
              v95 = 4;
              v49 = v18 as *mut [u8; 16];
              v11 = v94;
              /* kuna: unstructured goto to label_105dd59f4 */ panic!("kuna: unstructured goto to label_105dd59f4");
            }
            if v3 == b'\0' {
              if (CONCAT17(v124,v123) == *v32 && SUB168(v53,1) == *(&mut a2[1][1] as *mut i64)) && SUB164(v53,9) == *(&mut a2[1][9] as *mut i32) {
                /* kuna: unstructured goto to label_105dd4d14 */ panic!("kuna: unstructured goto to label_105dd4d14");
              }
              /* kuna: unstructured goto to label_105dd57dc */ panic!("kuna: unstructured goto to label_105dd57dc");
            }
            if SUB168(v53,1) != v33 || CONCAT17(v124,v123) != v40 {
              /* kuna: unstructured goto to label_105dd57dc */ panic!("kuna: unstructured goto to label_105dd57dc");
            }
// label_105dd4d14:
            if *(&mut v43[5] as *mut u8) & 1 == 0 {
              if v28 & 1 != 0 {
                /* kuna: unstructured goto to label_105dd57dc */ panic!("kuna: unstructured goto to label_105dd57dc");
              }
              v15._0_16_ = *a2;
              v145._0_16_ = a2[1];
              v128 = __RNvXss_NtCs3D23YHuNlAj_7deltadb7storageINtB5_11StorageNodeINtNtCs2EvyNBZUBuT_17delta_collections5btree9BTreeNodeNtNtB7_4seal14ObservedSealIdNtB5_16StorageAllocatorEENtNtNtCs8Mbv00yxnRz_4core3ops5deref5Deref5derefB7_(a0 as i64 + 600);
              v129 = 0;
              v122 = 0x2;
              v27 = __RINvMso_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB6_5BTreeNtNtCs3D23YHuNlAj_7deltadb13worktree_text20InsertionExtentEntryNtNtB11_7storage16StorageAllocatorE12find_iterateKb1_NCINvB2_3getINtNtCs8Mbv00yxnRz_4core6option6OptionNtNtB11_5delta7DeltaIdEE0EB11_(0,&mut v14,v15) as *mut u64;
              if ((v27 != core::ptr::null_mut__ && (*v27 == v48)) && (*(&mut v27[1] as *mut u8) == v3)) {
                if v3 != b'\0' { // branch-flip
                  if *((v27 as i64 + 0x11) as *mut i64) != v33 || *((v27 as i64 + 9) as *mut u64) != v40 {
                    /* kuna: unstructured goto to label_105dd5180 */ panic!("kuna: unstructured goto to label_105dd5180");
                  }
                }
                else {
                  v50 = (*((v27 as i64 + 9) as *mut u64) & 0xff00ff00ff00ff00) >> 8 | (*((v27 as i64 + 9) as *mut u64) & 0xff00ff00ff00ff) << 8;
                  v50 = (v50 & 0xffff0000ffff0000) >> 0x10 | (v50 & 0xffff0000ffff) << 0x10;
                  v52 = v50 >> 0x20 | v50 << 0x20;
                  v50 = (*v32 & 0xff00ff00ff00ff00) >> 8 | (*v32 & 0xff00ff00ff00ff) << 8;
                  v50 = (v50 & 0xffff0000ffff0000) >> 0x10 | (v50 & 0xffff0000ffff) << 0x10;
                  v50 = v50 >> 0x20 | v50 << 0x20;
                  if v52 != v50 { // branch-flip
// label_105dd5170:
                    v26 = 1;
                    if v52 < v50 {
                      v26 = -1;
                    }
                  }
                  else {
                    v50 = (*((v27 as i64 + 0x11) as *mut u64) & 0xff00ff00ff00ff00) >> 8 | (*((v27 as i64 + 0x11) as *mut u64) & 0xff00ff00ff00ff) << 8;
                    v50 = (v50 & 0xffff0000ffff0000) >> 0x10 | (v50 & 0xffff0000ffff) << 0x10;
                    v52 = v50 >> 0x20 | v50 << 0x20;
                    v50 = (*(&mut a2[1][1] as *mut u64) & 0xff00ff00ff00ff00) >> 8 | (*(&mut a2[1][1] as *mut u64) & 0xff00ff00ff00ff) << 8;
                    v50 = (v50 & 0xffff0000ffff0000) >> 0x10 | (v50 & 0xffff0000ffff) << 0x10;
                    v50 = v50 >> 0x20 | v50 << 0x20;
                    if v52 != v50 {
                      /* kuna: unstructured goto to label_105dd5170 */ panic!("kuna: unstructured goto to label_105dd5170");
                    }
                    v5 = (*((v27 as i64 + 0x19) as *mut u32) & 0xff00ff00) >> 8 | (*((v27 as i64 + 0x19) as *mut u32) & 0xff00ff) << 8;
                    v52 = (v5 >> 0x10 | v5 << 0x10) as u64;
                    v5 = (*(&mut a2[1][9] as *mut u32) & 0xff00ff00) >> 8 | (*(&mut a2[1][9] as *mut u32) & 0xff00ff) << 8;
                    v50 = (v5 >> 0x10 | v5 << 0x10) as u64;
                    if v52 != v50 {
                      /* kuna: unstructured goto to label_105dd5170 */ panic!("kuna: unstructured goto to label_105dd5170");
                    }
                    v26 = 0;
                  }
                  if v26 != 0 {
                    /* kuna: unstructured goto to label_105dd5180 */ panic!("kuna: unstructured goto to label_105dd5180");
                  }
                }
                v36 = &mut v27[4];
                v27 = &mut v27[5];
// label_105dd5238:
                __RNvMs7_NtCs3D23YHuNlAj_7deltadb13worktree_textINtB5_14InsertionStoreNtNtB7_7storage16StorageAllocatorE24validated_insertion_runsB7_(&mut v14,a0 as i64 + 0x230,a2,*v36,*v27);
                if v14 != 0xffffffffffffffff {
                  if v14 != 0 {
                    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(CONCAT71(v123,v122),v14 * 0x18,8);
                  }
                  v16._0_16_ = *a2;
                  v146._0_16_ = a2[1];
                  v128 = __RNvXss_NtCs3D23YHuNlAj_7deltadb7storageINtB5_11StorageNodeINtNtCs2EvyNBZUBuT_17delta_collections5btree9BTreeNodeNtNtB7_4seal14ObservedSealIdNtB5_16StorageAllocatorEENtNtNtCs8Mbv00yxnRz_4core3ops5deref5Deref5derefB7_(a0 as i64 + 600);
                  v129 = 0;
                  v122 = 0x2;
                  v27 = __RINvMso_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB6_5BTreeNtNtCs3D23YHuNlAj_7deltadb13worktree_text20InsertionExtentEntryNtNtB11_7storage16StorageAllocatorE12find_iterateKb1_NCINvB2_3getINtNtCs8Mbv00yxnRz_4core6option6OptionNtNtB11_5delta7DeltaIdEE0EB11_(0,&mut v14,v16) as *mut u64;
                  if ((v27 != core::ptr::null_mut__ && (*v27 == v48)) && (*(&mut v27[1] as *mut u8) == v3)) {
                    if v3 != b'\0' { // branch-flip
                      if *((v27 as i64 + 0x11) as *mut i64) != v33 || *((v27 as i64 + 9) as *mut u64) != v40 {
                        /* kuna: unstructured goto to label_105dd5350 */ panic!("kuna: unstructured goto to label_105dd5350");
                      }
                    }
                    else {
                      v50 = (*((v27 as i64 + 9) as *mut u64) & 0xff00ff00ff00ff00) >> 8 | (*((v27 as i64 + 9) as *mut u64) & 0xff00ff00ff00ff) << 8;
                      v50 = (v50 & 0xffff0000ffff0000) >> 0x10 | (v50 & 0xffff0000ffff) << 0x10;
                      v52 = v50 >> 0x20 | v50 << 0x20;
                      v50 = (*v32 & 0xff00ff00ff00ff00) >> 8 | (*v32 & 0xff00ff00ff00ff) << 8;
                      v50 = (v50 & 0xffff0000ffff0000) >> 0x10 | (v50 & 0xffff0000ffff) << 0x10;
                      v50 = v50 >> 0x20 | v50 << 0x20;
                      if v52 != v50 { // branch-flip
// label_105dd5340:
                        v26 = 1;
                        if v52 < v50 {
                          v26 = -1;
                        }
                      }
                      else {
                        v50 = (*((v27 as i64 + 0x11) as *mut u64) & 0xff00ff00ff00ff00) >> 8 | (*((v27 as i64 + 0x11) as *mut u64) & 0xff00ff00ff00ff) << 8;
                        v50 = (v50 & 0xffff0000ffff0000) >> 0x10 | (v50 & 0xffff0000ffff) << 0x10;
                        v52 = v50 >> 0x20 | v50 << 0x20;
                        v50 = (*(&mut a2[1][1] as *mut u64) & 0xff00ff00ff00ff00) >> 8 | (*(&mut a2[1][1] as *mut u64) & 0xff00ff00ff00ff) << 8;
                        v50 = (v50 & 0xffff0000ffff0000) >> 0x10 | (v50 & 0xffff0000ffff) << 0x10;
                        v50 = v50 >> 0x20 | v50 << 0x20;
                        if v52 != v50 {
                          /* kuna: unstructured goto to label_105dd5340 */ panic!("kuna: unstructured goto to label_105dd5340");
                        }
                        v5 = (*((v27 as i64 + 0x19) as *mut u32) & 0xff00ff00) >> 8 | (*((v27 as i64 + 0x19) as *mut u32) & 0xff00ff) << 8;
                        v52 = (v5 >> 0x10 | v5 << 0x10) as u64;
                        v5 = (*(&mut a2[1][9] as *mut u32) & 0xff00ff00) >> 8 | (*(&mut a2[1][9] as *mut u32) & 0xff00ff) << 8;
                        v50 = (v5 >> 0x10 | v5 << 0x10) as u64;
                        if v52 != v50 {
                          /* kuna: unstructured goto to label_105dd5340 */ panic!("kuna: unstructured goto to label_105dd5340");
                        }
                        v26 = 0;
                      }
                      if v26 != 0 {
                        /* kuna: unstructured goto to label_105dd5350 */ panic!("kuna: unstructured goto to label_105dd5350");
                      }
                    }
                    v27 = &mut v27[4];
// label_105dd5400:
                    v50 = v34 + v41;
                    if (!CARRY8(v34,v41) && (v50 <= v27[1])) {
                      v15._0_16_ = *a2;
                      v145._0_16_ = a2[1];
                      v128 = __RNvXss_NtCs3D23YHuNlAj_7deltadb7storageINtB5_11StorageNodeINtNtCs2EvyNBZUBuT_17delta_collections5btree9BTreeNodeNtNtB7_4seal14ObservedSealIdNtB5_16StorageAllocatorEENtNtNtCs8Mbv00yxnRz_4core3ops5deref5Deref5derefB7_(a0 as i64 + 0x280);
                      v129 = 0;
                      v122 = 0x2;
                      v35 = __RINvMso_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB6_5BTreeNtNtCs3D23YHuNlAj_7deltadb13worktree_text26RetainedInsertionRunsEntryNtNtB11_7storage16StorageAllocatorE12find_iterateKb1_NCINvB2_3getINtNtCs8Mbv00yxnRz_4core6option6OptionNtNtB11_5delta7DeltaIdEE0EB11_(0,&mut v14,v15);
                      if v35 != 0 { // branch-flip
                        if v34 != 0 {
                          v27 = (*((v35 + 0x20) as *mut i64) + 0x10) as *mut u64;
                          v36 = v27;
                          v52 = v41;
                          loop {
                            loop {
                              v38 = v36;
                              if v38 == &mut v27[*((v35 + 0x28) as *mut i64) * 3] {
                                /* kuna: unstructured goto to label_105dd55ac */ panic!("kuna: unstructured goto to label_105dd55ac");
                              }
                              v42 = *v38;
                              v37 = v38[2] + v42;
                              if CARRY8(v38[2],v42) {
                                /* kuna: unstructured goto to label_105dd55ac */ panic!("kuna: unstructured goto to label_105dd55ac");
                              }
                              v36 = &mut v38[3];
                              if !(v37 <= v52) {
                                break;
                              }
                            }
                            if v52 < v42 {
                              /* kuna: unstructured goto to label_105dd55ac */ panic!("kuna: unstructured goto to label_105dd55ac");
                            }
                            v1 = v50;
                            if v37 <= v50 {
                              v1 = v37;
                            }
                            if (CARRY8(v38[1],v52 - v42) || (CARRY8(v38[1] + (v52 - v42),v1 - v52))) {
                              /* kuna: unstructured goto to label_105dd55ac */ panic!("kuna: unstructured goto to label_105dd55ac");
                            }
                            v52 = v1;
                            if !(v37 < v50) {
                              break;
                            }
                          }
                        }
                      }
                      else if CARRY8(*v27,v50) {
                        /* kuna: unstructured goto to label_105dd55ac */ panic!("kuna: unstructured goto to label_105dd55ac");
                      }
                      v30 = 0;
                      /* kuna: unstructured goto to label_105dd54e8 */ panic!("kuna: unstructured goto to label_105dd54e8");
                    }
                  }
                  else {
// label_105dd5350:
                    v35 = *((a0 as i64 + 0x2d0) as *mut i64);
                    if v35 != 0 {
                      v47 = *((a0 as i64 + 0x2d8) as *mut i64);
                      loop {
                        v52 = *((v35 + 0x21a) as *mut u16) as u64;
                        v27 = (v35 + 0x150) as *mut u64;
                        v51 = (v35 + 9) as *mut ();
                        v44 = v52 << 5;
                        v50 = 0xffffffffffffffff;
                        loop {
                          if v44 == 0 {
                            /* kuna: unstructured goto to label_105dd53e8 */ panic!("kuna: unstructured goto to label_105dd53e8");
                          }
                          v37 = *((v51 as i64 + -9) as *mut u64);
                          v29 = v37 < v48;
                          if v48 < v37 {
                            v29 = 0xff;
                          }
                          if (v48 == v37 && (v29 = v3 - *((v51 as i64 + -1) as *mut u8), v29 == b'\0')) {
                            v26 = memcmp(v32,v51,v46);
                            v29 = 0 < v26;
                            if v26 <= -1 {
                              v29 = 0xff;
                            }
                          }
                          v51 = (v51 as i64 + 0x20) as *mut ();
                          v27 = &mut v27[2];
                          v50 += 1;
                          v44 -= 0x20;
                          if !(v29 == 0x1) {
                            break;
                          }
                        }
                        v52 = v50;
                        if v29 == b'\0' {
                          break;
                        }
// label_105dd53e8:
                        if v47 == 0 {
                          /* kuna: unstructured goto to label_105dd55ac */ panic!("kuna: unstructured goto to label_105dd55ac");
                        }
                        v35 = *((v35 + v52 * 8 + 0x220) as *mut i64);
                        v47 -= 1;
                      }
                      /* kuna: unstructured goto to label_105dd5400 */ panic!("kuna: unstructured goto to label_105dd5400");
                    }
                  }
// label_105dd55ac:
                  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
                  v94 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x120,8) as *mut u64;
                  if v94 == core::ptr::null_mut__ {
                    __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x120);
                  }
                  *v94 = 0;
                  v94[2] = 0;
                  v94[5] = 0;
                  v94[0xb] = 0;
                  v94[0xc] = 8;
                  v94[0xd] = 0;
                  *(&mut v94[0xf] as *mut u8) = 2;
                  *(&mut v94[0x18] as *mut u8) = 2;
                  *(&mut v94[0x1e] as *mut u8) = 2;
                  v94[0x1f] = 0;
                  v94[0x20] = 0;
                  *(&mut v94[0x21] as *mut u8) = 0;
                  v53 = *a1;
                  v89 = SUB164(v53,0xc);
                  v88 = SUB164(v53,8);
                  v87 = SUB168(v53,0);
                  v91 = ((*(a1[1] as *mut u64) as u64) >> 8) as [u8; 7];
                  v90 = *(a1[1] as *mut u64) as u8;
                  v93 = ((*(&mut a1[1][8] as *mut u64) as u64) >> 8) as [u8; 7];
                  v92 = *(&mut a1[1][8] as *mut u64) as u8;
                  /* kuna: unstructured goto to label_105dd55fc */ panic!("kuna: unstructured goto to label_105dd55fc");
                }
                v15._0_8_ = CONCAT71(v123,v122);
                v46 = *(*a1 as *mut u64);
                v30 = *((*a1 as i64 + 8) as *mut u8);
                __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
                v94 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x120,8) as *mut u64;
                if v94 == core::ptr::null_mut__ {
                  __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x120);
                }
                *v94 = 0;
                v94[2] = 0;
                v94[5] = 0;
                v94[0xb] = 0;
                v94[0xc] = 8;
                v94[0xd] = 0;
                *(&mut v94[0xf] as *mut u8) = 2;
                *(&mut v94[0x18] as *mut u8) = 2;
                *(&mut v94[0x1e] as *mut u8) = 2;
                v94[0x1f] = 0;
                v94[0x20] = 0;
                *(&mut v94[0x21] as *mut u8) = 0;
                __RNvXs4_NtCs6SvTSpOxgPN_6anyhow5errorNtB7_5ErrorNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(v15);
                v53 = *((*a1 as i64 + 9) as *mut [u8; 16]);
                v91 = SUB167(v53,8);
                v90 = SUB161(v53,7);
                v89 = SUB164(v53,3);
                v88._1_3_ = SUB163(v53,0);
                v88 = CONCAT31(v88._1_3_,v30);
                v93 = ((*(&mut a1[1][8] as *mut u64) as u64) >> 8) as [u8; 7];
                v92 = *(&mut a1[1][8] as *mut u64) as u8;
                v96 = 0;
                v87 = v46;
                /* kuna: unstructured goto to label_105dd59f4 */ panic!("kuna: unstructured goto to label_105dd59f4");
              }
// label_105dd5180:
              v35 = *((a0 as i64 + 0x2d0) as *mut i64);
              if v35 != 0 {
                v47 = *((a0 as i64 + 0x2d8) as *mut i64);
                loop {
                  v52 = *((v35 + 0x21a) as *mut u16) as u64;
                  v51 = (v35 + 9) as *mut ();
                  v44 = v52 << 5;
                  v50 = 0xffffffffffffffff;
                  v27 = (v35 + 0x158) as *mut u64;
                  loop {
                    v36 = v27;
                    if v44 == 0 {
                      /* kuna: unstructured goto to label_105dd521c */ panic!("kuna: unstructured goto to label_105dd521c");
                    }
                    v37 = *((v51 as i64 + -9) as *mut u64);
                    v29 = v37 < v48;
                    if v48 < v37 {
                      v29 = 0xff;
                    }
                    if (v48 == v37 && (v29 = v3 - *((v51 as i64 + -1) as *mut u8), v29 == b'\0')) {
                      v26 = memcmp(v32,v51,v46);
                      v29 = 0 < v26;
                      if v26 <= -1 {
                        v29 = 0xff;
                      }
                    }
                    v51 = (v51 as i64 + 0x20) as *mut ();
                    v27 = &mut v36[2];
                    v50 += 1;
                    v44 -= 0x20;
                    if !(v29 == 0x1) {
                      break;
                    }
                  }
                  v52 = v50;
                  if v29 == b'\0' {
                    break;
                  }
// label_105dd521c:
                  if v47 == 0 {
                    /* kuna: unstructured goto to label_105dd58ec */ panic!("kuna: unstructured goto to label_105dd58ec");
                  }
                  v35 = *((v35 + v52 * 8 + 0x220) as *mut i64);
                  v47 -= 1;
                }
                v36 = &mut v36[1];
                /* kuna: unstructured goto to label_105dd5238 */ panic!("kuna: unstructured goto to label_105dd5238");
              }
// label_105dd58ec:
              v46 = *(*a1 as *mut u64);
              v30 = *((*a1 as i64 + 8) as *mut u8);
              v45 = *(a1[1] as *mut u64);
              v2 = *(&mut a1[1][8] as *mut u64);
              __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
              v94 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x120,8) as *mut u64;
              if v94 == core::ptr::null_mut__ {
                __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x120);
              }
              *v94 = 0;
              v94[2] = 0;
              v94[5] = 0;
              v94[0xb] = 0;
              v94[0xc] = 8;
              v94[0xd] = 0;
              *(&mut v94[0xf] as *mut u8) = 2;
              *(&mut v94[0x18] as *mut u8) = 2;
              *(&mut v94[0x1e] as *mut u8) = 2;
              v94[0x1f] = 0;
              v94[0x20] = 0;
              *(&mut v94[0x21] as *mut u8) = 0;
              v89 = *((*a1 as i64 + 0xc) as *mut u32);
              v88 = CONCAT31(*((*a1 as i64 + 9) as *mut u32) as [u8; 3],v30);
              v91 = ((v45 as u64) >> 8) as [u8; 7];
              v90 = v45 as u8;
              v93 = ((v2 as u64) >> 8) as [u8; 7];
              v92 = v2 as u8;
              v87 = v46;
// label_105dd55fc:
              v95 = 4;
              v49 = v18 as *mut [u8; 16];
              v11 = v94;
              /* kuna: unstructured goto to label_105dd59f4 */ panic!("kuna: unstructured goto to label_105dd59f4");
            }
            if v4 & 1 == 0 {
              /* kuna: unstructured goto to label_105dd57dc */ panic!("kuna: unstructured goto to label_105dd57dc");
            }
            if v28 == 0 && v34 == 0 {
// label_105dd4d34:
              v30 = 1;
              /* kuna: unstructured goto to label_105dd54e8 */ panic!("kuna: unstructured goto to label_105dd54e8");
            }
            v140._0_16_ = *(&mut v43[1] as *mut [u8; 16]);
            v142 = SUB168(*(&mut v43[3] as *mut [u8; 16]),8);
            v141 = SUB168(*(&mut v43[3] as *mut [u8; 16]),0);
            v143._1_3_ = *((v43 as i64 + 0x29) as *mut u32) as [u8; 3];
            v143 = CONCAT31(v143._1_3_,1);
            v144 = *((v43 as i64 + 0x2c) as *mut u32);
            v35 = *((a0 as i64 + 0x138) as *mut i64);
            v20 = v41; // branch-flip
            if *((a0 as i64 + 0x120) as *mut i64) != 0 {
              if v35 != 0 {
                /* kuna: unstructured goto to label_105dd59fc */ panic!("kuna: unstructured goto to label_105dd59fc");
              }
              v14 = 0;
              v35 = a0 as i64 + 0x120;
            }
            else {
              v14 = 1;
              if v35 == 0 {
                v14 = 2;
              }
            }
            v126 = 0;
            v125 = (((a0 as i64 + 0x118) as u64) >> 8) as [u8; 7];
            v10 = v125;
            v124 = (a0 as i64 + 0x118) as u8;
            v9 = v124;
            v123 = ((v35 as u64) >> 8) as [u8; 7];
            v122 = v35 as u8;
            v15._8_8_ = v140._0_8_;
            v15._0_8_ = v41;
            v145._8_8_ = v141;
            v145._0_8_ = v140._8_8_;
            v8._8_4_ = v143;
            v8._0_8_ = v142;
            v8._12_4_ = v144;
            __RNvMs6_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB5_13FragmentIndexNtNtB7_5delta7DeltaIdNtNtB7_7storage16StorageAllocatorE29seek_to_fragment_at_or_beforeB7_(v16,a0 as i64 + 0x118,&mut v14,v15);
            if v147 == 0x2 {
// label_105dd5848:
              v46 = *(*a1 as *mut u64);
              v30 = *((*a1 as i64 + 8) as *mut u8);
              v45 = *(a1[1] as *mut u64);
              v2 = *(&mut a1[1][8] as *mut u64);
              __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
              v94 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x120,8) as *mut u64;
              if v94 == core::ptr::null_mut__ {
                __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x120);
              }
              *v94 = 0;
              v94[2] = 0;
              v94[5] = 0;
              v94[0xb] = 0;
              v94[0xc] = 8;
              v94[0xd] = 0;
              *(&mut v94[0xf] as *mut u8) = 2;
              *(&mut v94[0x18] as *mut u8) = 2;
              *(&mut v94[0x1e] as *mut u8) = 2;
              v94[0x1f] = 0;
              v94[0x20] = 0;
              *(&mut v94[0x21] as *mut u8) = 0;
              v89 = *((*a1 as i64 + 0xc) as *mut u32);
              v88 = CONCAT31(*((*a1 as i64 + 9) as *mut u32) as [u8; 3],v30);
              v91 = ((v45 as u64) >> 8) as [u8; 7];
              v90 = v45 as u8;
              v93 = ((v2 as u64) >> 8) as [u8; 7];
              v92 = v2 as u8;
              v96 = 0;
              v95 = 4;
              v49 = v18 as *mut [u8; 16];
              v87 = v46;
              v11 = v94;
              /* kuna: unstructured goto to label_105dd59f4 */ panic!("kuna: unstructured goto to label_105dd59f4");
            }
            __RNvMs6_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB5_13FragmentIndexNtNtB7_5delta7DeltaIdNtNtB7_7storage16StorageAllocatorE25direct_extent_from_cursorB7_(v19,&mut v14,&mut v20);
            if v28 & 1 != 0 { // branch-flip
              if v19[0] == 2 {
                /* kuna: unstructured goto to label_105dd5848 */ panic!("kuna: unstructured goto to label_105dd5848");
              }
              v25 = v138 < v28;
              if v138 == v28 {
                v25 = v28 == 0 && v139 < v34;
              }
              v50 = v139;
              if !v25 {
                v50 = v34;
              }
              v30 = 1;
              if (v138 & 1 == 0 && (v25)) {
                if v50 == 0 {
                  /* kuna: unstructured goto to label_105dd57dc */ panic!("kuna: unstructured goto to label_105dd57dc");
                }
                v52 = v50 + v41;
                if CARRY8(v50,v41) {
                  /* kuna: unstructured goto to label_105dd5a14 */ panic!("kuna: unstructured goto to label_105dd5a14");
                }
                loop {
                  v140._8_8_ = v135;
                  v140._0_8_ = v134;
                  v142 = v137;
                  v141 = v136;
                  v143._1_3_ = v132 as [u8; 3];
                  v143 = CONCAT31(v143._1_3_,1);
                  v144 = CONCAT31(v133,v132._3_1_);
                  v35 = *((a0 as i64 + 0x138) as *mut i64);
                  v20 = v52; // branch-flip
                  if *((a0 as i64 + 0x120) as *mut i64) != 0 {
                    if v35 != 0 {
                      /* kuna: unstructured goto to label_105dd59fc */ panic!("kuna: unstructured goto to label_105dd59fc");
                    }
                    v14 = 0;
                    v35 = a0 as i64 + 0x120;
                  }
                  else {
                    v14 = 1;
                    if v35 == 0 {
                      v14 = 2;
                    }
                  }
                  v126 = 0;
                  v123 = ((v35 as u64) >> 8) as [u8; 7];
                  v122 = v35 as u8;
                  v15._8_8_ = v134;
                  v15._0_8_ = v52;
                  v145._8_8_ = v136;
                  v145._0_8_ = v135;
                  v8._8_4_ = v143;
                  v8._0_8_ = v137;
                  v8._12_4_ = v144;
                  v124 = v9;
                  v125 = v10;
                  __RNvMs6_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB5_13FragmentIndexNtNtB7_5delta7DeltaIdNtNtB7_7storage16StorageAllocatorE29seek_to_fragment_at_or_beforeB7_(v16,a0 as i64 + 0x118,&mut v14,v15);
                  if (v147 == 0x2 || (__RNvMs6_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB5_13FragmentIndexNtNtB7_5delta7DeltaIdNtNtB7_7storage16StorageAllocatorE25direct_extent_from_cursorB7_(v19,&mut v14,&mut v20), v19[0] == 2)) {
                    /* kuna: unstructured goto to label_105dd5848 */ panic!("kuna: unstructured goto to label_105dd5848");
                  }
                  if v138 != 0 {
                    break;
                  }
                  if v139 == 0 {
                    /* kuna: unstructured goto to label_105dd57dc */ panic!("kuna: unstructured goto to label_105dd57dc");
                  }
                  v25 = CARRY8(v139,v52);
                  v52 = v139 + v52;
                  if v25 {
                    /* kuna: unstructured goto to label_105dd5a14 */ panic!("kuna: unstructured goto to label_105dd5a14");
                  }
                }
// label_105dd5168:
                v30 = 1;
              }
            }
            else {
              if v19[0] == 2 {
                /* kuna: unstructured goto to label_105dd5848 */ panic!("kuna: unstructured goto to label_105dd5848");
              }
              v25 = v138 < v28;
              if v138 == v28 {
                v25 = v28 == 0 && v139 < v34;
              }
              v50 = v34;
              if (v25 && (v50 = v139, v138 & 1 != 0)) {
                /* kuna: unstructured goto to label_105dd4d34 */ panic!("kuna: unstructured goto to label_105dd4d34");
              }
              if v50 == 0 {
                /* kuna: unstructured goto to label_105dd57dc */ panic!("kuna: unstructured goto to label_105dd57dc");
              }
              v52 = v50 + v41;
              if CARRY8(v50,v41) {
                /* kuna: unstructured goto to label_105dd5a14 */ panic!("kuna: unstructured goto to label_105dd5a14");
              }
              v50 = v34 - v50;
              if v50 == 0 {
                /* kuna: unstructured goto to label_105dd5168 */ panic!("kuna: unstructured goto to label_105dd5168");
              }
              loop {
                v140._8_8_ = v135;
                v140._0_8_ = v134;
                v142 = v137;
                v141 = v136;
                v143._1_3_ = v132 as [u8; 3];
                v143 = CONCAT31(v143._1_3_,1);
                v144 = CONCAT31(v133,v132._3_1_);
                v35 = *((a0 as i64 + 0x138) as *mut i64);
                v20 = v52; // branch-flip
                if *((a0 as i64 + 0x120) as *mut i64) != 0 {
                  if v35 != 0 {
                    /* kuna: unstructured goto to label_105dd59fc */ panic!("kuna: unstructured goto to label_105dd59fc");
                  }
                  v14 = 0;
                  v35 = a0 as i64 + 0x120;
                }
                else {
                  v14 = 1;
                  if v35 == 0 {
                    v14 = 2;
                  }
                }
                v126 = 0;
                v123 = ((v35 as u64) >> 8) as [u8; 7];
                v122 = v35 as u8;
                v15._8_8_ = v134;
                v15._0_8_ = v52;
                v145._8_8_ = v136;
                v145._0_8_ = v135;
                v8._8_4_ = v143;
                v8._0_8_ = v137;
                v8._12_4_ = v144;
                v124 = v9;
                v125 = v10;
                __RNvMs6_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB5_13FragmentIndexNtNtB7_5delta7DeltaIdNtNtB7_7storage16StorageAllocatorE29seek_to_fragment_at_or_beforeB7_(v16,a0 as i64 + 0x118,&mut v14,v15);
                if (v147 == 0x2 || (__RNvMs6_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB5_13FragmentIndexNtNtB7_5delta7DeltaIdNtNtB7_7storage16StorageAllocatorE25direct_extent_from_cursorB7_(v19,&mut v14,&mut v20), v19[0] == 2)) {
                  /* kuna: unstructured goto to label_105dd5848 */ panic!("kuna: unstructured goto to label_105dd5848");
                }
                v37 = v50;
                if (v138 == 0 && ((v139 < v50 && (v37 = v139, v139 == 0)))) {
                  /* kuna: unstructured goto to label_105dd57dc */ panic!("kuna: unstructured goto to label_105dd57dc");
                }
                v25 = CARRY8(v37,v52);
                v52 = v37 + v52;
                if v25 {
                  /* kuna: unstructured goto to label_105dd5a14 */ panic!("kuna: unstructured goto to label_105dd5a14");
                }
                v30 = 1;
                v50 -= v37;
                if !(v50 != 0) {
                  break;
                }
              }
            }
// label_105dd54e8:
            v123 = (v134 >> 8) as [u8; 7];
            v122 = v134 as u8;
            v125 = (v135 >> 8) as [u8; 7];
            v124 = v135 as u8;
            v128 = v137;
            v127 = (v136 >> 0x20) as u32;
            v126 = v136 as u32;
            v129._0_5_ = CONCAT41(v132,v30);
            v129 = CONCAT44(CONCAT31(v133,v132._3_1_),v129 as u32);
            v14 = v41;
            if __RNvNtNtCs3D23YHuNlAj_7deltadb13worktree_text18content_projection19append_content_span(&mut v21,&mut v14,v28,v34) & 1 != 0 {
              /* kuna: unstructured goto to label_105dd57dc */ panic!("kuna: unstructured goto to label_105dd57dc");
            }
            v43 = &mut v43[8];
            if !(v43 != &mut v55[v39 * 8]) {
              break;
            }
          }
        }
        v49 = v18 as *mut [u8; 16];
        if v54 != 0 {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v55,v54 << 6,8);
        }
        v123 = ((v130 as u64) >> 8) as [u8; 7];
        v122 = v130 as u8;
        v14 = v21;
        v125 = ((v131 as u64) >> 8) as [u8; 7];
        v124 = v131 as u8;
        __RINvMs6_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB6_13FragmentIndexNtNtB8_5delta7DeltaIdNtNtB8_7storage16StorageAllocatorE22from_visible_fragmentsINtNtCshxvaOLs88l5_5alloc3vec3VecTINtB6_10FragmentIdB15_ENtB6_6LengthEEEB8_(&mut v17,&mut v14);
        /* kuna: unstructured goto to label_105dd5644 */ panic!("kuna: unstructured goto to label_105dd5644");
      }
      v45 = v16._8_8_;
      if v146._0_8_ != 0 {
        v39 = 0;
        v33 = v146._0_8_;
        loop {
          if ((*((v16._8_8_ + v39 + 0x28) as *mut u8) != *((v87 + v39 + 0x28) as *mut u8) || (*((v16._8_8_ + v39 + 8) as *mut i64) != *((v87 + v39 + 8) as *mut i64))) || (v3 = *((v16._8_8_ + v39 + 0x10) as *mut u8), v3 != *((v87 + v39 + 0x10) as *mut u8))) {
            /* kuna: unstructured goto to label_105dd4b50 */ panic!("kuna: unstructured goto to label_105dd4b50");
          }
          if v3 != b'\0' { // branch-flip
            if *((v16._8_8_ + v39 + 0x19) as *mut i64) != *((v87 + v39 + 0x19) as *mut i64) || *((v16._8_8_ + v39 + 0x11) as *mut i64) != *((v87 + v39 + 0x11) as *mut i64) {
              /* kuna: unstructured goto to label_105dd4b50 */ panic!("kuna: unstructured goto to label_105dd4b50");
            }
          }
          else {
            v35 = v16._8_8_ + v39;
            v47 = v87 + v39;
            if (*((v35 + 0x11) as *mut i64) != *((v47 + 0x11) as *mut i64) || *((v35 + 0x19) as *mut i64) != *((v47 + 0x19) as *mut i64)) || *((v35 + 0x21) as *mut i32) != *((v47 + 0x21) as *mut i32) {
              /* kuna: unstructured goto to label_105dd4b50 */ panic!("kuna: unstructured goto to label_105dd4b50");
            }
          }
          if *((v16._8_8_ + v39) as *mut i64) != *((v87 + v39) as *mut i64) {
            /* kuna: unstructured goto to label_105dd4b50 */ panic!("kuna: unstructured goto to label_105dd4b50");
          }
          v35 = *((v16._8_8_ + v39 + 0x30) as *mut i64);
          if (v35 != *((v87 + v39 + 0x30) as *mut i64) || ((v35 == 0 && (*((v16._8_8_ + v39 + 0x38) as *mut i64) != *((v87 + v39 + 0x38) as *mut i64))))) {
            /* kuna: unstructured goto to label_105dd4b50 */ panic!("kuna: unstructured goto to label_105dd4b50");
          }
          v39 += 0x40;
          v33 -= 1;
          if !(v33 != 0) {
            break;
          }
        }
      }
      if v17 != 0 {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v87,v17 << 6,8);
      }
      if v16._0_8_ != 0 {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v45,v16._0_8_ << 6,8);
      }
    }
    memcpy(&mut v14,v12,0x328);
    __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtCs3D23YHuNlAj_7deltadb13worktree_text16WorktreeTextFileNtNtBG_7storage16StorageAllocatorEEBG_(a0);
    memcpy(a0,&mut v14,0x328);
    v45 = 0;
  }
  else {
    v45 = 0;
    __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtCs3D23YHuNlAj_7deltadb13worktree_text16WorktreeTextFileNtNtBG_7storage16StorageAllocatorEEBG_(v12);
  }
  return v45;
}