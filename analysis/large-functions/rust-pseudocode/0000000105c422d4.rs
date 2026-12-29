// Kuna 1.906 unsafe Rust pseudocode, not original or necessarily buildable source.
// Binary SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// Address: 0x105c422d4
// Symbol: __RNvMs6_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB5_13FragmentIndexNtNtB7_5delta7DeltaIdNtNtB7_7storage16StorageAllocatorE31overlay_effective_seal_intervalB7_
// Demangled: <deltadb::fragment_index::FragmentIndex<deltadb::delta::DeltaId, deltadb::storage::StorageAllocator>>::overlay_effective_seal_interval

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMs6_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB5_13FragmentIndexNtNtB7_5delta7DeltaIdNtNtB7_7storage16StorageAllocatorE31overlay_effective_seal_intervalB7_(mut a0: *mut (), mut a1: *mut i64, mut a2: *mut [u8; 16]) -> u64 // early-return, return-dupe
{
  let mut v1: *mut i64; // stack - 0x2fc8 | x8 | x9
  let mut v2: u32; // w25
  let mut v3: u8; // stack - 0x2fec | stack - 0x2ff4 | w20 | w21 | w8 | w9
  let mut v4: u8; // stack - 0x275f | stack - 0x284f | w19 | w20
  let mut v5: u8; // w22
  let mut v6: u8; // stack - 0x268f | stack - 0x27df | w0 | w19
  let mut v7: [u8; 16]; // q0 | q1 | stack - 0x2634 | stack - 0x2680 | stack - 0x26c0 | x1:x0
  let mut v8: [u8; 16]; // q2 | stack - 0x26b0 | stack - 0x2858
  let mut v9: u64; // stack - 0x268e | stack - 0x268f | stack - 0x2690 | stack - 0x284f | stack - 0x2850 | w19 | w21 | w8 | w9
  let mut v10: i64; // d0 | stack - 0x26f0 | x10
  let mut v11: u64; // stack - 0x2f90 | x10
  let mut v12: *mut [u8; 16]; // stack - 0x2fa8 | x8
  let mut v13: *mut u8; // stack - 0x2fe0 | x19 | x27 | x8
  let mut v14: u8; // stack - 0x2688 | w9
  let mut v15: [u8; 16]; // d1 | q0 | q1 | stack - 0x2840 | stack - 0x2848 | stack - 0x2850 | stack - 0x2868 | stack - 0x2870 | x0 | x8 | x9
  let mut v16: [u8; 16]; // d0 | q0 | stack - 0x2688 | stack - 0x268f | stack - 0x2690 | stack - 0x2720 | stack - 0x2848 | stack - 0x284f | stack - 0x2850 | stack - 0x2868 | w19 | w8 | x9
  let mut v17: u64; // d0 | stack - 0x2690 | stack - 0x2760 | w19 | w20 | w8 | w9
  let mut v18: i64; // q0 | stack - 0x2688 | stack - 0x2798 | stack - 0x2848
  let mut v19: i64; // q0 | stack - 0x27d8
  let mut v20: i64; // d0 | stack - 0x2658 | stack - 0x27e0 | stack - 0x2818 | w19 | w28
  let mut v21: [u8; 7]; // stack - 0x2687
  let mut v22: [u8; 16]; // d0 | q0 | stack - 0x2687 | stack - 0x2688 | stack - 0x268e | stack - 0x268f | stack - 0x2690 | stack - 0x2720 | w19 | w21 | w8 | x9
  let mut v23: [u64; 151]; // stack - 0x2518
  let mut v24: u32; // stack - 0x2fd4 | w0
  let mut v25: i32; // w0 | w8
  let mut v26: u64; // d0 | stack - 0x2688 | stack - 0x2690 | stack - 0x2700 | stack - 0x27a0 | stack - 0x2850 | x0 | x1 | x2 | x8
  let mut v27: u64; // d0 | q0 | q1 | stack - 0x2690 | stack - 0x26d8 | stack - 0x2840 | stack - 0x2868 | stack - 0x2870 | x0 | x21 | x24 | x8
  let mut v28: *mut u32; // x0
  let mut v29: u64; // x1
  let mut v30: i32; // stack - 0x2fac | w11 | w20 | w28 | w8
  let mut v31: *mut [u8; 16]; // stack - 0x2f80 | stack - 0x2fe8 | x19 | x8
  let mut v32: *mut u8; // stack - 0x2fe0 | x19 | x23 | x27 | x8
  let mut v33: *mut [u8; 16]; // stack - 0x2f98 | x20 | x27 | x8
  let mut v34: *mut [u8; 16]; // x8
  let mut v35: u64; // x0 | x8
  let mut v36: u64; // x8
  let mut v37: u64; // x8
  let mut v38: *mut i64; // stack - 0x2f88 | stack - 0x2fa0 | x0 | x19 | x21 | x23 | x8 | x9
  let mut v39: u8; // w12
  let mut v40: u8; // w12
  let mut v41: u8; // w12
  let mut v42: *mut i64; // x0 | x19
  let mut v43: *mut u64; // x19
  let mut v44: *mut u64; // x19
  let mut v45: u8; // w20
  let mut v46: u32; // stack - 0x2fb0 | w20 | w23
  let mut v47: u8; // stack - 0x268f | stack - 0x2ff0 | w19 | w20 | w21 | w8
  let mut v48: *mut u8; // x23
  let mut v49: u64; // x24
  let mut v50: u64; // d0 | q0 | stack - 0x2690 | stack - 0x26d8 | x0 | x19 | x24
  let mut v51: *mut (); // stack - 0x2fb8 | x0 | x25 | x8
  let mut v52: u8; // w26
  let mut v53: u8; // stack - 0x268f | stack - 0x27df | stack - 0x27e0 | stack - 0x284f | w19 | w26 | w28
  let mut v54: *mut [u8; 16]; // stack - 0x2f98 | x28
  let mut v55: u64; // d0 | q0 | q1 | stack - 0x2690 | stack - 0x26d8
  let mut v56: *mut *mut u8; // d0 | stack - 0x2690 | x8
  let mut v57: u32; // stack - 0x2fd4 | w0 | w8
  let mut v58: *mut *mut u8; // stack - 0x2fd0 | x9
  let mut v59: *mut i64; // stack - 0x2690 | stack - 0x2fc8 | x1 | x8 | x9
  let mut v60: *mut [u8; 16]; // stack - 0x2fc0 | x2 | x22 | x8
  let mut v61: *mut (); // stack - 0x2fb8 | x0 | x25 | x8
  let mut v62: u32; // stack - 0x2fb0 | w20
  let mut v63: u32; // stack - 0x2fac | w21 | w28
  let mut v64: *mut i64; // stack - 0x2fa0 | x21 | x23 | x8
  let mut v65: *mut [u8; 16]; // stack - 0x2f98 | x20 | x27 | x28 | x8
  let mut v66: *mut i64; // stack - 0x2f88 | x8 | x9
  let mut v67: *mut [u8; 16]; // stack - 0x2f80 | stack - 0x2fe8 | x19 | x8
  let mut v68: u32; // stack - 0x2f78 | w8
  let mut v69: [u8; 16]; // q0 | q1 | stack - 0x2840 | stack - 0x2860 | x10 | x8
  let mut v70: [u8; 16]; // q1 | stack - 0x2708 | stack - 0x2710 | stack - 0x2838 | stack - 0x2840 | stack - 0x2870 | x11 | x8
  let mut v71: [u8; 16]; // q0 | stack - 0x2700 | stack - 0x2830 | x8
  let mut v72: [u8; 16]; // d0 | q1 | stack - 0x2660 | stack - 0x2818 | stack - 0x2820 | x8
  let mut v73: i64; // q0 | stack - 0x2810
  let mut v74: u64; // stack - 0x2808
  let mut v75: u64; // stack - 0x2800
  let mut v76: u64; // stack - 0x27f8
  let mut v77: u64; // stack - 0x27f0
  let mut v78: i64; // stack - 0x27e8 | x8
  let mut v79: [u8; 16]; // q1 | stack - 0x2648 | stack - 0x27d0 | stack - 0x2808
  let mut v80: [u8; 16]; // q0 | q2 | stack - 0x27c0 | stack - 0x27f8
  let mut v81: i64; // stack - 0x27b0 | x8
  let mut v82: u64; // d0 | stack - 0x2658 | stack - 0x2690 | stack - 0x27a0 | stack - 0x2850 | w8
  let mut v83: [u8; 16]; // d1 | q1 | stack - 0x2680 | stack - 0x2790 | stack - 0x2840
  let mut v84: [u8; 16]; // q0 | stack - 0x2780 | stack - 0x2830
  let mut v85: i64; // stack - 0x2660 | stack - 0x2770 | stack - 0x2820 | x8
  let mut v86: u64; // q0 | stack - 0x2688 | stack - 0x2758
  let mut v87: u64; // d1 | stack - 0x2750
  let mut v88: u64; // q1 | stack - 0x2748
  let mut v89: [u8; 16]; // q0 | stack - 0x2740
  let mut v90: u64; // stack - 0x2660 | stack - 0x2730 | x8 | x9
  let mut v91: i64; // d0 | d1 | stack - 0x2710
  let mut v92: i64; // q0 | q1 | stack - 0x2708
  let mut v93: u64; // stack - 0x2700 | stack - 0x2830 | x8
  let mut v94: u8; // stack - 0x26e8 | w10
  let mut v95: [u8; 7]; // stack - 0x26e7
  let mut v96: u8; // stack - 0x26e0
  let mut v97: [u8; 7]; // stack - 0x26df
  let mut v98: u8; // stack - 0x26d8
  let mut v99: i32; // stack - 0x26d7 | w13
  let mut v100: [u8; 3]; // stack - 0x26d3
  let mut v101: [u8; 16]; // q0 | stack - 0x26d0 | w10 | x10
  let mut v102: i64; // stack - 0x26c0 | x10
  let mut v103: u8; // stack - 0x26b8 | w10
  let mut v104: [u8; 7]; // stack - 0x26b7
  let mut v105: u8; // stack - 0x26b0
  let mut v106: i64; // stack - 0x26af | x12
  let mut v107: i32; // stack - 0x26a7 | w14
  let mut v108: [u8; 3]; // stack - 0x26a3
  let mut v109: [u8; 16]; // q3 | stack - 0x26a0 | w10
  let mut v110: u32; // stack - 0x2680
  let mut v111: u32; // stack - 0x267c
  let mut v112: u8; // stack - 0x2678
  let mut v113: [u8; 7]; // stack - 0x2677
  let mut v114: [u8; 16]; // q0 | stack - 0x2670 | stack - 0x2740 | stack - 0x2780 | stack - 0x2830
  let mut v115: [u8; 16]; // d0 | q1 | stack - 0x2658 | stack - 0x2660 | stack - 0x2690 | stack - 0x2730 | stack - 0x2770 | stack - 0x27a0 | stack - 0x27e0 | stack - 0x2820 | stack - 0x2850 | x8 | x9
  let mut v116: i64; // q0 | stack - 0x2650 | stack - 0x2688 | stack - 0x2798 | stack - 0x27d8 | stack - 0x2848
  let mut v117: u64; // d1 | stack - 0x2648 | stack - 0x2790
  let mut v118: u64; // q1 | stack - 0x2640 | stack - 0x2788 | x8
  let mut v119: [u8; 16]; // q0 | stack - 0x2638 | stack - 0x2780 | stack - 0x27c0 | stack - 0x2830
  let mut v120: i64; // stack - 0x2628 | stack - 0x2660 | stack - 0x2770 | stack - 0x27b0 | stack - 0x2820 | x8
  let mut v121: u8; // stack - 0x2618
  let mut v122: u8; // stack - 0x25b8
  let mut v123: *mut u8; // stack - 0x2528 | x10
  let mut v124: u32; // stack - 0x2520 | w8
  let mut v125: u64; // stack - 0x2060
  let mut v126: u32; // stack - 0x1378
  let mut v127: u64; // stack - 0x1060
  
  v127 = 0;
  v125 = 0;
  v13 = &mut a2[3][8];
  v47 = *v13;
  v46 = v47 as u32;
  v3 = (*a2)[0];
  v62 = v47 as u32;
  v59 = a1;
  if v3 == 0 {
    if v62 == 0 {
      return 0;
    }
    /* kuna: unstructured goto to label_105c4234c */ panic!("kuna: unstructured goto to label_105c4234c");
  }
  if v3 != 1 {
    if v47 == 2 {
      return 0;
    }
// label_105c42380:
    v9._2_6_ = ((v59 as u64) >> 0x10) as [u8; 6];
    v9._1_1_ = ((v59 as u64) >> 8) as u8;
    v9._0_1_ = v59 as u8;
    v21 = 0x1062bf5;
    v14 = 0x14;
    return __RNvNtCs6SvTSpOxgPN_6anyhow9___private10format_err(0x10935ff06,&mut v9);
  }
  if v47 != 1 { // branch-flip
    if v47 != 2 {
      /* kuna: unstructured goto to label_105c42380 */ panic!("kuna: unstructured goto to label_105c42380");
    }
// label_105c4234c:
    v12 = core::ptr::null_mut__;
    v64 = 0x8 as *mut i64;
    v65 = core::ptr::null_mut__;
    v38 = *((a0 as i64 + 0xe8) as *mut *mut i64);
    if *((a0 as i64 + 0xd0) as *mut i64) == 0 {
      v11 = 1;
      if v38 == core::ptr::null_mut__ {
        v11 = 2;
      }
// label_105c423b4:
      v52 = SUB81(&mut v10,0);
      v68 = 0;
      v31 = (a0 as i64 + 200) as *mut [u8; 16];
      v114._0_16_ = *a2;
      v115._0_16_ = a2[1];
      v117 = SUB168(a2[2],8);
      v116 = SUB168(a2[2],0);
      v118 = *(a2[3] as *mut u64);
      v9._2_6_ = 0;
      v9._1_1_ = 0;
      v9._0_1_ = b'\0';
      v14 = 1;
      v112 = 0;
      v111 = 0;
      v110 = 0;
      v21 = 0;
      v7._12_4_ = 0;
      v7._0_12_ = v119._4_12_;
      v119._0_16_ = v7._0_16_ << 0x20;
      v66 = v38;
      v67 = v31;
      __RINvMsp_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB6_11BTreeCursorINtNtCs3D23YHuNlAj_7deltadb4seal21IndexedSealedIntervalNtNtB19_5delta7DeltaIdEINtNtCs8Mbv00yxnRz_4core6option6OptionINtB17_17SealedIntervalKeyB1X_EENtNtB19_7storage16StorageAllocatorE17seek_forward_withB2W_DINtB17_19SealedBoundaryOrderB1X_EEL_EB19_(&mut v11,&mut v9,0,a0,0x109931098);
      v38 = __RNvMsp_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_11BTreeCursorINtNtCs3D23YHuNlAj_7deltadb4seal21IndexedSealedIntervalNtNtB18_5delta7DeltaIdEINtNtCs8Mbv00yxnRz_4core6option6OptionINtB16_17SealedIntervalKeyB1W_EENtNtB18_7storage16StorageAllocatorE9prev_itemB18_(&mut v11) as *mut i64;
      v63 = v3 as u32;
      v51 = a0;
      v60 = a2;
      v61 = a0;
      v47 = v3;
      if v38 != core::ptr::null_mut__ {
        v27 = v38[0xc];
        v7._0_16_ = *(&mut v38[0xe] as *mut [u8; 16]);
        v9._2_6_ = (v27 >> 0x10) as [u8; 6];
        v9._1_1_ = (v27 >> 8) as u8;
        v47 = v9._1_1_;
        v9._0_1_ = v27 as u8;
        v21 = ((v38[0xd] as u64) >> 8) as [u8; 7];
        v14 = v38[0xd] as u8;
        v113 = SUB167(v7._0_16_,9);
        v112 = SUB161(v7._0_16_,8);
        v111 = SUB164(v7._0_16_,4);
        v110 = SUB164(v7._0_16_,0);
        v114._0_16_ = *(&mut v38[0x10] as *mut [u8; 16]);
        v115._0_8_ = v38[0x12];
        v41 = v39;
        if v9 as u8 != 0x2 { // branch-flip
          if v9 as u8 == 0x1 {
            if v63 != 0 {
              v3 = (*a2)[1];
              v46 = v3 as u32;
              v26 = __RNvMs6_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB5_13FragmentIndexNtNtB7_5delta7DeltaIdNtNtB7_7storage16StorageAllocatorE25cmp_fragment_id_positionsB7_(a0,&mut v9 as u64 | 8,&mut (*a2)[8]);
              v42 = v38;
              v41 = v40;
              if v26 & 0xff != 0 { // branch-flip
                if v26 as u32 & 0xff == 0xfe {
                  __RNvNtCs8Mbv00yxnRz_4core6option13expect_failed(_stored_seal_boundaries_must_resolve_in_their_fragment_indexalias_summary_covering_at_least_one_item_must_have_max_source_endSealedIntervalKeystartseal_idinterval_indexinternal_error__entered_unreachable_codeRepositoryDeltaVersionDeltaInsertionIdis_basebounded___unbounded_is_invalidunbounded___unbounded_is_invalidderived_file_tree_entries_should_have_a_visible_ownerInodeIdordinalStartfragment_idEnd_,0x3b,0x109931598); // return-dupe
                  __RNvNtCs8Mbv00yxnRz_4core9panicking18panic_bounds_check(0,0,0x109931218); // return-dupe, warn: funcboundflow: fall-through reached the next function entry; truncating flow here
                }
                v46 = v62;
                if (v26 as u8) <= 0xff {
                  /* kuna: unstructured goto to label_105c425fc */ panic!("kuna: unstructured goto to label_105c425fc");
                }
              }
              else if v47 != 0 {
                if v3 & 1 == 0 {
                  /* kuna: unstructured goto to label_105c425f8 */ panic!("kuna: unstructured goto to label_105c425f8");
                }
              }
            }
            /* kuna: unstructured goto to label_105c424e8 */ panic!("kuna: unstructured goto to label_105c424e8");
          }
          v47 = v3;
          if v63 == 0 {
            /* kuna: unstructured goto to label_105c424e8 */ panic!("kuna: unstructured goto to label_105c424e8");
          }
        }
        else {
// label_105c424e8:
          v54 = v65;
          v45 = v46 as u8;
          v47 = *(&mut v38[4] as *mut u8);
          if v47 != 1 { // branch-flip
            v42 = (*(&mut v38[0xc] as *mut u8) as u64) as *mut i64;
            if *(&mut v38[0xc] as *mut u8) == 1 {
// label_105c42528:
              v16._0_16_ = *(&mut v38[0xe] as *mut [u8; 16]);
              v70._0_16_ = *(&mut v38[0x10] as *mut [u8; 16]);
              v52 = *(&mut v38[0x12] as *mut u8);
              v48 = v38[0xd] as *mut u8;
              a2 = (*((v38 as i64 + 0x61) as *mut u8) as u64) as *mut [u8; 16];
            }
          }
          else {
            v27 = v38[6];
            v9._2_6_ = (v27 >> 0x10) as [u8; 6];
            v9._1_1_ = (v27 >> 8) as u8;
            v9._0_1_ = v27 as u8;
            v21 = ((v38[7] as u64) >> 8) as [u8; 7];
            v14 = v38[7] as u8;
            v111 = ((v38[8] as u64) >> 0x20) as u32;
            v110 = v38[8] as u32;
            v113 = ((v38[9] as u64) >> 8) as [u8; 7];
            v112 = v38[9] as u8;
            v45 = *(&mut v38[10] as *mut u8);
            v49 = v38[5];
            v41 = *((v38 as i64 + 0x21) as *mut u8);
            v42 = (*(&mut v38[0xc] as *mut u8) as u64) as *mut i64;
            if *(&mut v38[0xc] as *mut u8) == 1 {
              /* kuna: unstructured goto to label_105c42528 */ panic!("kuna: unstructured goto to label_105c42528");
            }
          }
          v2 = *(&mut v38[0xb] as *mut u32);
          v10 = *v38;
          v95 = ((v38[1] as u64) >> 8) as [u8; 7];
          v94 = v38[1] as u8;
          v27 = v38[3];
          v97 = ((v38[2] as u64) >> 8) as [u8; 7];
          v96 = v38[2] as u8;
          v100 = (v27 >> 0x28) as [u8; 3];
          v99 = (v27 >> 8) as i32;
          v98 = v27 as u8;
          v22[1] = v9._1_1_;
          v22[0] = v9 as u8;
          v22._2_6_ = v9._2_6_;
          v22._9_7_ = v21;
          v22[8] = v14;
          v91 = CONCAT44(v111,v110);
          v92 = CONCAT71(v113,v112);
          v15._0_16_ = v16._0_16_;
          v69._0_16_ = v70._0_16_;
          if v65 == v12 {
            __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtCs3D23YHuNlAj_7deltadb4seal21IndexedSealedIntervalNtNtBR_5delta7DeltaIdEE8grow_oneBR_(&mut v12);
          }
          v38 = &mut v64[v54 as i64 * 0x13];
          *v38 = v10;
          v38[1] = CONCAT71(v95,v94);
          v38[2] = CONCAT71(v97,v96);
          v38[3] = CONCAT35(v100,CONCAT41(v99,v98));
          *(&mut v38[4] as *mut u8) = v47;
          *((v38 as i64 + 0x21) as *mut u8) = v41;
          v38[5] = v49;
          v38[6] = v22._0_8_;
          v38[7] = v22._8_8_;
          v38[8] = v91;
          v38[9] = v92;
          *(&mut v38[10] as *mut u8) = v45;
          *(&mut v38[0xb] as *mut u32) = v2;
          *(&mut v38[0xc] as *mut u8) = v42 as u8;
          *((v38 as i64 + 0x61) as *mut u8) = a2 as u8;
          v38[0xd] = v48 as i64;
          v38[0xe] = v15._0_8_;
          v38[0xf] = v15._8_8_;
          *(&mut v38[0x10] as *mut [u8; 16]) = v69._0_16_;
          *(&mut v38[0x12] as *mut u8) = v52;
          v65 = &mut (*v54)[1] as *mut [u8; 16];
          a2 = v60;
          v51 = v61;
        }
// label_105c425f8:
        v46 = v62;
      }
// label_105c425fc:
      if v68 != 0 {
        v58 = &mut v13;
        v3 = a2[3][9];
// label_105c42618:
        v53 = &mut v10 as u8;
        v32 = v58[v68 as u64 * 0xe + 0xc];
        if *(v32 as *mut i64) != 1 {
          /* kuna: unstructured goto to label_105c4282c */ panic!("kuna: unstructured goto to label_105c4282c");
        }
        if ((*(&mut v32[0x1318] as *mut u32) as u64) as *mut u8) <= v58[v68 as u64 * 0xe + 0xd] {
          /* kuna: unstructured goto to label_105c4282c */ panic!("kuna: unstructured goto to label_105c4282c");
        }
        v32 = &mut v32[v58[v68 as u64 * 0xe + 0xd] as i64 * 0x98];
        v50 = *(&mut v32[0x1340] as *mut u64);
        v9._2_6_ = ((v50 as u64) >> 0x10) as [u8; 6];
        v9._1_1_ = ((v50 as u64) >> 8) as u8;
        v6 = v9._1_1_;
        v9._0_1_ = v50 as u8;
        v21 = ((*(&mut v32[0x1348] as *mut u64) as u64) >> 8) as [u8; 7];
        v14 = *(&mut v32[0x1348] as *mut u64) as u8;
        v111 = ((*(&mut v32[0x1350] as *mut u64) as u64) >> 0x20) as u32;
        v110 = *(&mut v32[0x1350] as *mut u64) as u32;
        v113 = ((*(&mut v32[0x1358] as *mut u64) as u64) >> 8) as [u8; 7];
        v112 = *(&mut v32[0x1358] as *mut u64) as u8;
        v114._0_16_ = *(&mut v32[0x1360] as *mut [u8; 16]);
        v115._0_8_ = *(&mut v32[0x1370] as *mut u64);
        if v9 as u8 != b'\0' { // branch-flip
          v48 = v32;
          if v9 as u8 != 0x1 { // branch-flip
            if v46 != 2 {
              /* kuna: unstructured goto to label_105c4282c */ panic!("kuna: unstructured goto to label_105c4282c");
            }
          }
          else {
            if v46 != 1 {
              if v46 == 2 {
                /* kuna: unstructured goto to label_105c4268c */ panic!("kuna: unstructured goto to label_105c4268c");
              }
              /* kuna: unstructured goto to label_105c4282c */ panic!("kuna: unstructured goto to label_105c4282c");
            }
            v42 = (v9._1_1_ as u64) as *mut i64;
            v26 = __RNvMs6_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB5_13FragmentIndexNtNtB7_5delta7DeltaIdNtNtB7_7storage16StorageAllocatorE25cmp_fragment_id_positionsB7_(v51,&mut v14,&mut a2[4]);
            if v26 & 0xff != 0 {
              if v26 as u32 & 0xff == 0xfe {
                __RNvNtCs8Mbv00yxnRz_4core6option13expect_failed(_stored_seal_boundaries_must_resolve_in_their_fragment_indexalias_summary_covering_at_least_one_item_must_have_max_source_endSealedIntervalKeystartseal_idinterval_indexinternal_error__entered_unreachable_codeRepositoryDeltaVersionDeltaInsertionIdis_basebounded___unbounded_is_invalidunbounded___unbounded_is_invalidderived_file_tree_entries_should_have_a_visible_ownerInodeIdordinalStartfragment_idEnd_,0x3b,0x109931598);
                __RNvNtCs8Mbv00yxnRz_4core9panicking18panic_bounds_check(0,0,0x109931218);
              }
              v30 = (v26 as u8) as u32;
              if 1 <= v30 {
                /* kuna: unstructured goto to label_105c4282c */ panic!("kuna: unstructured goto to label_105c4282c");
              }
              /* kuna: unstructured goto to label_105c426a0 */ panic!("kuna: unstructured goto to label_105c426a0");
            }
            if v6 == 0 {
              if v3 & 1 == 0 {
                /* kuna: unstructured goto to label_105c4269c */ panic!("kuna: unstructured goto to label_105c4269c");
              }
              /* kuna: unstructured goto to label_105c4282c */ panic!("kuna: unstructured goto to label_105c4282c");
            }
            if v3 & 1 == 0 {
              /* kuna: unstructured goto to label_105c4268c */ panic!("kuna: unstructured goto to label_105c4268c");
            }
          }
// label_105c4269c:
          v30 = 0;
        }
        else {
// label_105c4268c:
          v30 = 0xff;
        }
// label_105c426a0:
        v33 = v65;
        v6 = v32[0x1340];
        if v6 == 1 {
          v50 = *(&mut v32[0x1350] as *mut u64);
          v9._2_6_ = ((v50 as u64) >> 0x10) as [u8; 6];
          v9._1_1_ = ((v50 as u64) >> 8) as u8;
          v9._0_1_ = v50 as u8;
          v21 = ((*(&mut v32[0x1358] as *mut u64) as u64) >> 8) as [u8; 7];
          v14 = *(&mut v32[0x1358] as *mut u64) as u8;
          v111 = ((*(&mut v32[0x1360] as *mut u64) as u64) >> 0x20) as u32;
          v110 = *(&mut v32[0x1360] as *mut u64) as u32;
          v113 = ((*(&mut v32[0x1368] as *mut u64) as u64) >> 8) as [u8; 7];
          v112 = *(&mut v32[0x1368] as *mut u64) as u8;
          v54 = (v32[0x1370] as u64) as *mut [u8; 16];
          v42 = *(&mut v32[0x1348] as *mut *mut i64);
          v47 = v32[0x1341];
        }
        v46 = *(&mut v32[0x1378] as *mut u32);
        v48 = (v46 as u64) as *mut u8;
        v5 = v32[0x1380];
        if v5 == 1 {
          v16._0_16_ = *(&mut v32[0x1390] as *mut [u8; 16]);
          v70._0_16_ = *(&mut v32[0x13a0] as *mut [u8; 16]);
          v53 = v32[0x13b0];
          v51 = *(&mut v32[5000] as *mut *mut ());
          v49 = v32[0x1381] as u64;
        }
        v10 = *(&mut v32[0x1320] as *mut i64);
        v95 = ((*(&mut v32[0x1328] as *mut u64) as u64) >> 8) as [u8; 7];
        v94 = *(&mut v32[0x1328] as *mut u64) as u8;
        v50 = *(&mut v32[0x1338] as *mut u64);
        v97 = ((*(&mut v32[0x1330] as *mut u64) as u64) >> 8) as [u8; 7];
        v96 = *(&mut v32[0x1330] as *mut u64) as u8;
        v100 = ((v50 as u64) >> 0x28) as [u8; 3];
        v99 = ((v50 as u64) >> 8) as i32;
        v98 = v50 as u8;
        v22[1] = v9._1_1_;
        v22[0] = v9 as u8;
        v22._2_6_ = v9._2_6_;
        v22._9_7_ = v21;
        v22[8] = v14;
        v91 = CONCAT44(v111,v110);
        v92 = CONCAT71(v113,v112);
        v15._0_16_ = v16._0_16_;
        v69._0_16_ = v70._0_16_;
        v24 = v6 as u32;
        if v65 == v12 {
          v57 = v6 as u32;
          __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtCs3D23YHuNlAj_7deltadb4seal21IndexedSealedIntervalNtNtBR_5delta7DeltaIdEE8grow_oneBR_(&mut v12);
          v24 = v57;
        }
        v38 = &mut v64[v33 as i64 * 0x13];
        *v38 = v10;
        v38[1] = CONCAT71(v95,v94);
        v38[2] = CONCAT71(v97,v96);
        v38[3] = CONCAT35(v100,CONCAT41(v99,v98));
        *(&mut v38[4] as *mut u8) = v24 as u8;
        *((v38 as i64 + 0x21) as *mut u8) = v47;
        v38[5] = v42 as i64;
        v38[6] = v22._0_8_;
        v38[7] = v22._8_8_;
        v38[8] = v91;
        v38[9] = v92;
        *(&mut v38[10] as *mut u8) = v54 as u8;
        *(&mut v38[0xb] as *mut u32) = v46;
        *(&mut v38[0xc] as *mut u8) = v5;
        *((v38 as i64 + 0x61) as *mut u8) = v49 as u8;
        v38[0xd] = v51 as i64;
        *(&mut v38[0xe] as *mut [u8; 16]) = v15._0_16_;
        *(&mut v38[0x10] as *mut [u8; 16]) = v69._0_16_;
        *(&mut v38[0x12] as *mut u8) = v53;
        v33 = &mut (*v33)[1] as *mut [u8; 16];
        v65 = v33;
        if v30 & 0xff == 0 {
          a2 = v60;
          v51 = v61;
          v46 = v62;
          /* kuna: unstructured goto to label_105c42830 */ panic!("kuna: unstructured goto to label_105c42830");
        }
        __RNvMsp_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_11BTreeCursorINtNtCs3D23YHuNlAj_7deltadb4seal21IndexedSealedIntervalNtNtB18_5delta7DeltaIdEINtNtCs8Mbv00yxnRz_4core6option6OptionINtB16_17SealedIntervalKeyB1W_EENtNtB18_7storage16StorageAllocatorE4nextB18_(&mut v11);
        a2 = v60;
        v51 = v61;
        v46 = v62;
        if v68 == 0 {
          /* kuna: unstructured goto to label_105c4282c */ panic!("kuna: unstructured goto to label_105c4282c");
        }
        /* kuna: unstructured goto to label_105c42618 */ panic!("kuna: unstructured goto to label_105c42618");
      }
// label_105c4282c:
      v33 = v65;
// label_105c42830:
      if v33 <= (0xd79435e50d7941 as *mut [u8; 16]) {
        /* kuna: unstructured goto to label_105c4285c */ panic!("kuna: unstructured goto to label_105c4285c");
      }
      v50 = 0;
      loop {
        __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(v50,v48);
        v33 = v34;
// label_105c4285c:
        v48 = (&mut (*v33)[2] as i64 * 0x98) as *mut u8;
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
        v50 = 8;
        v27 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v48,8);
        if !(v27 == 0) {
          break;
        }
      }
      v15._8_8_ = v27;
      v15._0_8_ = &mut (*v33)[2] as u64;
      v8._8_8_ = 0;
      v8._0_8_ = v69._8_8_;
      v69._0_16_ = v8._0_16_ << 0x40;
      v17 = *(*a2 as *mut u64);
      v86 = *(&mut (*a2)[8] as *mut u64);
      v87 = *(a2[1] as *mut u64);
      v88 = *(&mut a2[1][8] as *mut u64);
      v89._0_16_ = a2[2];
      v90 = *(a2[3] as *mut u64);
      if v65 != core::ptr::null_mut__ {
        v27 = v65 as i64 * 0x98;
        v58 = *v59 as *mut *mut u8;
        v57 = *(&mut v59[1] as *mut u8) as u32;
        v47 = (*a2)[1];
        v3 = a2[3][9];
        v38 = v64;
// label_105c42990:
        v30 = v63;
        v16._0_16_ = *(&mut v38[4] as *mut [u8; 16]);
        v70._0_16_ = *(&mut v38[6] as *mut [u8; 16]);
        v71._0_16_ = *(&mut v38[8] as *mut [u8; 16]);
        v72._8_8_ = v38[0xc];
        v72._0_8_ = v38[10];
        v73 = v38[0xd];
        v79._0_16_ = *(&mut v38[0xe] as *mut [u8; 16]);
        v75 = SUB168(v79._0_16_,8);
        v74 = SUB168(v79._0_16_,0);
        v80._0_16_ = *(&mut v38[0x10] as *mut [u8; 16]);
        v77 = SUB168(v80._0_16_,8);
        v76 = SUB168(v80._0_16_,0);
        v78 = v38[0x12];
        v81 = v38[0x12];
        v20 = v38[0xc];
        v19 = v38[0xd];
        v55 = v38[0xc];
        v9._2_6_ = (v55 >> 0x10) as [u8; 6];
        v9._1_1_ = (v55 >> 8) as u8;
        v53 = v9._1_1_;
        v9._0_1_ = v55 as u8;
        v21 = ((v38[0xd] as u64) >> 8) as [u8; 7];
        v14 = v38[0xd] as u8;
        v111 = ((v38[0xe] as u64) >> 0x20) as u32;
        v110 = v38[0xe] as u32;
        v113 = ((v38[0xf] as u64) >> 8) as [u8; 7];
        v112 = v38[0xf] as u8;
        v114._0_16_ = *(&mut v38[0x10] as *mut [u8; 16]);
        v115._0_8_ = v38[0x12];
        if v9 as u8 != b'\0' {
          if v9 as u8 != 0x1 {
            if v63 != 2 {
              /* kuna: unstructured goto to label_105c42a5c */ panic!("kuna: unstructured goto to label_105c42a5c");
            }
            /* kuna: unstructured goto to label_105c42960 */ panic!("kuna: unstructured goto to label_105c42960");
          }
          if v63 != 0 { // branch-flip
            if v63 == 2 {
              /* kuna: unstructured goto to label_105c42960 */ panic!("kuna: unstructured goto to label_105c42960");
            }
            v26 = __RNvMs6_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB5_13FragmentIndexNtNtB7_5delta7DeltaIdNtNtB7_7storage16StorageAllocatorE25cmp_fragment_id_positionsB7_(v51,&mut v14,&mut (*a2)[8]);
            if v26 & 0xff != 0 { // branch-flip
              if v26 as u32 & 0xff == 0xfe {
                __RNvNtCs8Mbv00yxnRz_4core6option13expect_failed(_stored_seal_boundaries_must_resolve_in_their_fragment_indexalias_summary_covering_at_least_one_item_must_have_max_source_endSealedIntervalKeystartseal_idinterval_indexinternal_error__entered_unreachable_codeRepositoryDeltaVersionDeltaInsertionIdis_basebounded___unbounded_is_invalidunbounded___unbounded_is_invalidderived_file_tree_entries_should_have_a_visible_ownerInodeIdordinalStartfragment_idEnd_,0x3b,0x109931598);
                __RNvNtCs8Mbv00yxnRz_4core9panicking18panic_bounds_check(0,0,0x109931218);
              }
              if b'\0' < (v26 as u8) {
                /* kuna: unstructured goto to label_105c42a5c */ panic!("kuna: unstructured goto to label_105c42a5c");
              }
            }
            else if (v53 | v47 ^ 1) & 1 == 0 {
              /* kuna: unstructured goto to label_105c42a5c */ panic!("kuna: unstructured goto to label_105c42a5c");
            }
          }
          else {
// label_105c42a5c:
            v82 = v16._0_8_;
            v18 = v16._8_8_;
            v83._0_16_ = v70._0_16_;
            v84._0_16_ = v71._0_16_;
            v85 = v72._0_8_;
            if v16[0] != 0x2 {
              v53 = v16[1];
              if v16[0] != 0x1 {
                if v46 != 0 {
                  if v30 != 0 {
                    v10 = *v38;
                    v95 = ((v38[1] as u64) >> 8) as [u8; 7];
                    v94 = v38[1] as u8;
                    v55 = v38[3];
                    v97 = ((v38[2] as u64) >> 8) as [u8; 7];
                    v96 = v38[2] as u8;
                    v100 = (v55 >> 0x28) as [u8; 3];
                    v99 = (v55 >> 8) as i32;
                    v98 = v55 as u8;
                    v9._2_6_ = SUB166(v16._0_16_,2);
                    v21 = SUB167(v16._0_16_,9);
                    v14 = SUB161(v16._0_16_,8);
                    v111 = SUB164(v70._0_16_,4);
                    v110 = SUB164(v70._0_16_,0);
                    v113 = SUB167(v70._0_16_,9);
                    v112 = SUB161(v70._0_16_,8);
                    v114._0_16_ = v71._0_16_;
                    v116 = *(&mut (*a2)[8] as *mut i64);
                    v115._8_8_ = *(*a2 as *mut u64);
                    v115._0_8_ = v72._0_8_;
                    v118 = SUB168(a2[1],8);
                    v117 = SUB168(a2[1],0);
                    v119._0_16_ = a2[2];
                    v120 = *(a2[3] as *mut i64);
                    v9._0_1_ = v16[0];
                    v9._1_1_ = v16[1];
                    __RNvMs6_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB5_13FragmentIndexNtNtB7_5delta7DeltaIdNtNtB7_7storage16StorageAllocatorE23push_effective_seal_runB7_(v51,v15,&mut v10,&mut v9);
                    /* kuna: unstructured goto to label_105c42b2c */ panic!("kuna: unstructured goto to label_105c42b2c");
                  }
                  /* kuna: unstructured goto to label_105c42b44 */ panic!("kuna: unstructured goto to label_105c42b44");
                }
                /* kuna: unstructured goto to label_105c42e74 */ panic!("kuna: unstructured goto to label_105c42e74");
              }
              if v46 == 0 {
                /* kuna: unstructured goto to label_105c42e74 */ panic!("kuna: unstructured goto to label_105c42e74");
              }
              if v46 == 2 {
// label_105c42a94:
                if v30 == 0 {
                  /* kuna: unstructured goto to label_105c42b44 */ panic!("kuna: unstructured goto to label_105c42b44");
                }
                v4 = v16[1];
                v26 = __RNvMs6_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB5_13FragmentIndexNtNtB7_5delta7DeltaIdNtNtB7_7storage16StorageAllocatorE25cmp_fragment_id_positionsB7_(v51,&mut v16[8],&mut (*a2)[8]);
                if v26 & 0xff != 0 { // branch-flip
                  if v26 as u32 & 0xff == 0xfe {
                    __RNvNtCs8Mbv00yxnRz_4core6option13expect_failed(_stored_seal_boundaries_must_resolve_in_their_fragment_indexalias_summary_covering_at_least_one_item_must_have_max_source_endSealedIntervalKeystartseal_idinterval_indexinternal_error__entered_unreachable_codeRepositoryDeltaVersionDeltaInsertionIdis_basebounded___unbounded_is_invalidunbounded___unbounded_is_invalidderived_file_tree_entries_should_have_a_visible_ownerInodeIdordinalStartfragment_idEnd_,0x3b,0x109931598);
                    __RNvNtCs8Mbv00yxnRz_4core9panicking18panic_bounds_check(0,0,0x109931218);
                  }
                  if (v26 as u8) <= 0xff {
// label_105c42ed4:
                    v10 = *v38;
                    v95 = ((v38[1] as u64) >> 8) as [u8; 7];
                    v94 = v38[1] as u8;
                    v55 = v38[3];
                    v97 = ((v38[2] as u64) >> 8) as [u8; 7];
                    v96 = v38[2] as u8;
                    v100 = (v55 >> 0x28) as [u8; 3];
                    v99 = (v55 >> 8) as i32;
                    v98 = v55 as u8;
                    v9._2_6_ = SUB166(v16._0_16_,2);
                    v9._1_1_ = SUB161(v16._0_16_,1);
                    v9._0_1_ = SUB161(v16._0_16_,0);
                    v21 = SUB167(v16._0_16_,9);
                    v14 = SUB161(v16._0_16_,8);
                    v111 = SUB164(v70._0_16_,4);
                    v110 = SUB164(v70._0_16_,0);
                    v113 = SUB167(v70._0_16_,9);
                    v112 = SUB161(v70._0_16_,8);
                    v114._0_16_ = v71._0_16_;
                    v116 = *(&mut (*a2)[8] as *mut i64);
                    v115._8_8_ = *(*a2 as *mut u64);
                    v115._0_8_ = v72._0_8_;
                    v118 = SUB168(a2[1],8);
                    v117 = SUB168(a2[1],0);
                    v119._0_16_ = a2[2];
                    v120 = *(a2[3] as *mut i64);
                    __RNvMs6_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB5_13FragmentIndexNtNtB7_5delta7DeltaIdNtNtB7_7storage16StorageAllocatorE23push_effective_seal_runB7_(v51,v15,&mut v10,&mut v9);
                  }
                }
                else if (v4 != b'\0' && (v47 & 1 == 0)) {
                  /* kuna: unstructured goto to label_105c42ed4 */ panic!("kuna: unstructured goto to label_105c42ed4");
                }
                v4 = v16[1];
                v26 = __RNvMs6_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB5_13FragmentIndexNtNtB7_5delta7DeltaIdNtNtB7_7storage16StorageAllocatorE25cmp_fragment_id_positionsB7_(v51,&mut v16[8],&mut (*a2)[8]);
                if v26 & 0xff != 0 { // branch-flip
                  if v26 as u32 & 0xff == 0xfe {
                    __RNvNtCs8Mbv00yxnRz_4core6option13expect_failed(_stored_seal_boundaries_must_resolve_in_their_fragment_indexalias_summary_covering_at_least_one_item_must_have_max_source_endSealedIntervalKeystartseal_idinterval_indexinternal_error__entered_unreachable_codeRepositoryDeltaVersionDeltaInsertionIdis_basebounded___unbounded_is_invalidunbounded___unbounded_is_invalidderived_file_tree_entries_should_have_a_visible_ownerInodeIdordinalStartfragment_idEnd_,0x3b,0x109931598);
                    __RNvNtCs8Mbv00yxnRz_4core9panicking18panic_bounds_check(0,0,0x109931218);
                  }
                  if (v26 as u8) <= 0xff {
// label_105c42b2c:
                    v82 = *(*a2 as *mut u64);
                    v18 = *(&mut (*a2)[8] as *mut i64);
                    v83._0_16_ = a2[1];
                    v84._0_16_ = a2[2];
                    v85 = *(a2[3] as *mut i64);
                  }
                }
                else if (v4 != b'\0' && (v47 & 1 == 0)) {
                  /* kuna: unstructured goto to label_105c42b2c */ panic!("kuna: unstructured goto to label_105c42b2c");
                }
// label_105c42b44:
                v26 = v82;
                if v17 as u8 != 0x2 {
                  if v17 as u8 != 0x1 { // branch-flip
                    if v82 as u8 != b'\0' {
                      /* kuna: unstructured goto to label_105c42bb8 */ panic!("kuna: unstructured goto to label_105c42bb8");
                    }
                  }
                  else if v82 as u8 != b'\0' {
                    if v82 as u8 != 0x2 { // branch-flip
                      v4 = v17._1_1_;
                      v35 = __RNvMs6_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB5_13FragmentIndexNtNtB7_5delta7DeltaIdNtNtB7_7storage16StorageAllocatorE25cmp_fragment_id_positionsB7_(v51,&mut v17 as u64 | 8,&mut v18);
                      if v35 & 0xff != 0 { // branch-flip
                        if v35 as u32 & 0xff == 0xfe {
                          __RNvNtCs8Mbv00yxnRz_4core6option13expect_failed(_stored_seal_boundaries_must_resolve_in_their_fragment_indexalias_summary_covering_at_least_one_item_must_have_max_source_endSealedIntervalKeystartseal_idinterval_indexinternal_error__entered_unreachable_codeRepositoryDeltaVersionDeltaInsertionIdis_basebounded___unbounded_is_invalidunbounded___unbounded_is_invalidderived_file_tree_entries_should_have_a_visible_ownerInodeIdordinalStartfragment_idEnd_,0x3b,0x109931598);
                          __RNvNtCs8Mbv00yxnRz_4core9panicking18panic_bounds_check(0,0,0x109931218);
                        }
                        if (v35 as u8) <= 0xff {
                          /* kuna: unstructured goto to label_105c42bb8 */ panic!("kuna: unstructured goto to label_105c42bb8");
                        }
                      }
                      else if (v4 != b'\0' && (v26 & 0x100 == 0)) {
                        /* kuna: unstructured goto to label_105c42bb8 */ panic!("kuna: unstructured goto to label_105c42bb8");
                      }
                    }
                    else {
// label_105c42bb8:
                      v116 = v18;
                      v117 = v83._0_8_;
                      v118 = v83._8_8_;
                      v119._0_16_ = v84._0_16_;
                      v120 = v85;
                      v9._2_6_ = ((v17 as u64) >> 0x10) as [u8; 6];
                      v9._1_1_ = ((v17 as u64) >> 8) as u8;
                      v9._0_1_ = v17 as u8;
                      v21 = ((v86 as u64) >> 8) as [u8; 7];
                      v14 = v86 as u8;
                      v113 = ((v88 as u64) >> 8) as [u8; 7];
                      v112 = v88 as u8;
                      v111 = ((v87 as u64) >> 0x20) as u32;
                      v110 = v87 as u32;
                      v114._0_16_ = v89._0_16_;
                      v115._8_8_ = v82;
                      v115._0_8_ = v90;
                      __RNvMs6_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB5_13FragmentIndexNtNtB7_5delta7DeltaIdNtNtB7_7storage16StorageAllocatorE23push_effective_seal_runB7_(v51,v15,v59,&mut v9);
                    }
                  }
                }
                v46 = v62;
                v53 = v20 as u8;
                if v20 as u8 != 0 { // branch-flip
                  if v20 as u8 != 1 { // branch-flip
                    if v62 != 2 {
                      /* kuna: unstructured goto to label_105c42c54 */ panic!("kuna: unstructured goto to label_105c42c54");
                    }
                  }
                  else if v62 == 1 {
                    v6 = v20._1_1_;
                    v26 = __RNvMs6_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB5_13FragmentIndexNtNtB7_5delta7DeltaIdNtNtB7_7storage16StorageAllocatorE25cmp_fragment_id_positionsB7_(v51,&mut v19,&mut a2[4]);
                    if v26 & 0xff != 0 { // branch-flip
                      if v26 as u32 & 0xff == 0xfe {
                        __RNvNtCs8Mbv00yxnRz_4core6option13expect_failed(_stored_seal_boundaries_must_resolve_in_their_fragment_indexalias_summary_covering_at_least_one_item_must_have_max_source_endSealedIntervalKeystartseal_idinterval_indexinternal_error__entered_unreachable_codeRepositoryDeltaVersionDeltaInsertionIdis_basebounded___unbounded_is_invalidunbounded___unbounded_is_invalidderived_file_tree_entries_should_have_a_visible_ownerInodeIdordinalStartfragment_idEnd_,0x3b,0x109931598);
                        __RNvNtCs8Mbv00yxnRz_4core9panicking18panic_bounds_check(0,0,0x109931218);
                      }
                      if 0x1 <= (v26 as u8) {
// label_105c42c54:
                        v32 = v13;
                        /* kuna: unstructured goto to label_105c42c74 */ panic!("kuna: unstructured goto to label_105c42c74");
                      }
                    }
                    else if (v6 | v3 ^ 1) & 1 == 0 {
                      /* kuna: unstructured goto to label_105c42c54 */ panic!("kuna: unstructured goto to label_105c42c54");
                    }
                  }
                  v32 = &mut v20 as *mut u8;
                }
                else {
                  v32 = &mut v20 as *mut u8;
                }
// label_105c42c74:
                v17 = *(v32 as *mut u64);
                v86 = *(&mut v32[8] as *mut u64);
                v87 = *(&mut v32[0x10] as *mut u64);
                v88 = *(&mut v32[0x18] as *mut u64);
                v89._0_16_ = *(&mut v32[0x20] as *mut [u8; 16]);
                v90 = *(&mut v32[0x30] as *mut u64);
                v56 = *v38 as *mut *mut u8;
                v9._2_6_ = ((v56 as u64) >> 0x10) as [u8; 6];
                v9._1_1_ = ((v56 as u64) >> 8) as u8;
                v9._0_1_ = v56 as u8;
                v21 = ((v38[1] as u64) >> 8) as [u8; 7];
                v14 = v38[1] as u8;
                v111 = ((v38[2] as u64) >> 0x20) as u32;
                v110 = v38[2] as u32;
                v113 = ((v38[3] as u64) >> 8) as [u8; 7];
                v112 = v38[3] as u8;
                v30 = 0;
                if v56 < v58 {
                  v30 = 0xffffffff;
                }
                if v56 == v58 {
                  v30 = v14 - v57;
                  if v30 == 0 {
                    v26 = 0x10;
                    if v14 == 0 {
                      v26 = 0x14;
                    }
                    v25 = memcmp(&mut v21,(v59 as i64 + 9) as *mut u8,v26);
                    v30 = 0;
                    if v25 <= -1 {
                      v30 = 0xffffffff;
                    }
                  }
                }
                v1 = v59;
                if v30 & 0x80 == 0 {
                  v1 = &mut v9;
                }
                v55 = v1[3];
                v10 = *v1;
                v95 = ((v1[1] as u64) >> 8) as [u8; 7];
                v94 = v1[1] as u8;
                v97 = ((v1[2] as u64) >> 8) as [u8; 7];
                v96 = v1[2] as u8;
                v100 = (v55 >> 0x28) as [u8; 3];
                v99 = (v55 >> 8) as i32;
                v98 = v55 as u8;
                v115._8_8_ = *(v32 as *mut u64);
                v116 = *(&mut v32[8] as *mut i64);
                v117 = *(&mut v32[0x10] as *mut u64);
                v118 = *(&mut v32[0x18] as *mut u64);
                v119._0_16_ = *(&mut v32[0x20] as *mut [u8; 16]);
                v120 = *(&mut v32[0x30] as *mut i64);
                v9._2_6_ = (v82 >> 0x10) as [u8; 6];
                v9._1_1_ = (v82 >> 8) as u8;
                v9._0_1_ = v82 as u8;
                v21 = ((v18 as u64) >> 8) as [u8; 7];
                v14 = v18 as u8;
                v113 = SUB167(v83._0_16_,9);
                v112 = SUB161(v83._0_16_,8);
                v111 = SUB164(v83._0_16_,4);
                v110 = SUB164(v83._0_16_,0);
                v114._0_16_ = v84._0_16_;
                v115._0_8_ = v85;
                __RNvMs6_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB5_13FragmentIndexNtNtB7_5delta7DeltaIdNtNtB7_7storage16StorageAllocatorE23push_effective_seal_runB7_(v51,v15,&mut v10,&mut v9);
                if v53 != 0 {
                  if v53 != 1 { // branch-flip
                    if v46 != 2 {
// label_105c42dbc:
                      v32 = v13;
                      v10 = *v38;
                      v95 = ((v38[1] as u64) >> 8) as [u8; 7];
                      v94 = v38[1] as u8;
                      v55 = v38[3];
                      v97 = ((v38[2] as u64) >> 8) as [u8; 7];
                      v96 = v38[2] as u8;
                      v100 = (v55 >> 0x28) as [u8; 3];
                      v99 = (v55 >> 8) as i32;
                      v98 = v55 as u8;
                      v50 = *(v13 as *mut u64);
                      v9._2_6_ = ((v50 as u64) >> 0x10) as [u8; 6];
                      v9._1_1_ = ((v50 as u64) >> 8) as u8;
                      v9._0_1_ = v50 as u8;
                      v21 = ((*(&mut v13[8] as *mut u64) as u64) >> 8) as [u8; 7];
                      v14 = *(&mut v13[8] as *mut u64) as u8;
                      v111 = ((*(&mut v13[0x10] as *mut u64) as u64) >> 0x20) as u32;
                      v110 = *(&mut v13[0x10] as *mut u64) as u32;
                      v113 = ((*(&mut v13[0x18] as *mut u64) as u64) >> 8) as [u8; 7];
                      v112 = *(&mut v13[0x18] as *mut u64) as u8;
                      v114._0_16_ = *(&mut v13[0x20] as *mut [u8; 16]);
                      v116 = v19;
                      v115._8_8_ = v20;
                      v115._0_8_ = *(&mut v13[0x30] as *mut u64);
                      v118 = SUB168(v79._0_16_,8);
                      v117 = SUB168(v79._0_16_,0);
                      v119._0_16_ = v80._0_16_;
                      v120 = v81;
                      __RNvMs6_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB5_13FragmentIndexNtNtB7_5delta7DeltaIdNtNtB7_7storage16StorageAllocatorE23push_effective_seal_runB7_(v51,v15,&mut v10,&mut v9);
                      v17 = *(v32 as *mut u64);
                      v86 = *(&mut v32[8] as *mut u64);
                      v87 = *(&mut v32[0x10] as *mut u64);
                      v88 = *(&mut v32[0x18] as *mut u64);
                      v89._0_16_ = *(&mut v32[0x20] as *mut [u8; 16]);
                      v90 = *(&mut v32[0x30] as *mut u64);
                    }
                  }
                  else {
                    if v46 == 0 {
                      /* kuna: unstructured goto to label_105c42dbc */ panic!("kuna: unstructured goto to label_105c42dbc");
                    }
                    if v46 != 2 {
                      v53 = v20._1_1_;
                      v26 = __RNvMs6_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB5_13FragmentIndexNtNtB7_5delta7DeltaIdNtNtB7_7storage16StorageAllocatorE25cmp_fragment_id_positionsB7_(v51,&mut v19,&mut a2[4]);
                      if v26 & 0xff != 0 { // branch-flip
                        if v26 as u32 & 0xff == 0xfe {
                          __RNvNtCs8Mbv00yxnRz_4core6option13expect_failed(_stored_seal_boundaries_must_resolve_in_their_fragment_indexalias_summary_covering_at_least_one_item_must_have_max_source_endSealedIntervalKeystartseal_idinterval_indexinternal_error__entered_unreachable_codeRepositoryDeltaVersionDeltaInsertionIdis_basebounded___unbounded_is_invalidunbounded___unbounded_is_invalidderived_file_tree_entries_should_have_a_visible_ownerInodeIdordinalStartfragment_idEnd_,0x3b,0x109931598);
                          __RNvNtCs8Mbv00yxnRz_4core9panicking18panic_bounds_check(0,0,0x109931218);
                        }
                        if 0x1 <= (v26 as u8) {
                          /* kuna: unstructured goto to label_105c42dbc */ panic!("kuna: unstructured goto to label_105c42dbc");
                        }
                      }
                      else if (v53 | v3 ^ 1) & 1 == 0 {
                        /* kuna: unstructured goto to label_105c42dbc */ panic!("kuna: unstructured goto to label_105c42dbc");
                      }
                    }
                  }
                }
                /* kuna: unstructured goto to label_105c42984 */ panic!("kuna: unstructured goto to label_105c42984");
              }
              v26 = __RNvMs6_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB5_13FragmentIndexNtNtB7_5delta7DeltaIdNtNtB7_7storage16StorageAllocatorE25cmp_fragment_id_positionsB7_(v51,&mut v16[8],&mut a2[4]);
              if v26 & 0xff != 0 {
                if v26 as u32 & 0xff != 0xfe {
                  if (v26 as u8) <= 0xff {
                    /* kuna: unstructured goto to label_105c42a94 */ panic!("kuna: unstructured goto to label_105c42a94");
                  }
                  /* kuna: unstructured goto to label_105c42e74 */ panic!("kuna: unstructured goto to label_105c42e74");
                }
                __RNvNtCs8Mbv00yxnRz_4core6option13expect_failed(_stored_seal_boundaries_must_resolve_in_their_fragment_indexalias_summary_covering_at_least_one_item_must_have_max_source_endSealedIntervalKeystartseal_idinterval_indexinternal_error__entered_unreachable_codeRepositoryDeltaVersionDeltaInsertionIdis_basebounded___unbounded_is_invalidunbounded___unbounded_is_invalidderived_file_tree_entries_should_have_a_visible_ownerInodeIdordinalStartfragment_idEnd_,0x3b,0x109931598);
                __RNvNtCs8Mbv00yxnRz_4core9panicking18panic_bounds_check(0,0,0x109931218);
              }
              if (v53 != 0 && (v3 & 1 == 0)) {
                /* kuna: unstructured goto to label_105c42a94 */ panic!("kuna: unstructured goto to label_105c42a94");
              }
            }
// label_105c42e74:
            if v17 as u8 == 0x2 {
              /* kuna: unstructured goto to label_105c42960 */ panic!("kuna: unstructured goto to label_105c42960");
            }
            if v17 as u8 != 0x1 { // branch-flip
              if v46 != 0 {
                /* kuna: unstructured goto to label_105c428f8 */ panic!("kuna: unstructured goto to label_105c428f8");
              }
            }
            else if v46 != 0 {
              if v46 != 2 { // branch-flip
                v4 = v17._1_1_;
                v26 = __RNvMs6_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB5_13FragmentIndexNtNtB7_5delta7DeltaIdNtNtB7_7storage16StorageAllocatorE25cmp_fragment_id_positionsB7_(v51,&mut v17 as u64 | 8,&mut a2[4]);
                if v26 & 0xff != 0 { // branch-flip
                  if v26 as u32 & 0xff == 0xfe {
                    __RNvNtCs8Mbv00yxnRz_4core6option13expect_failed(_stored_seal_boundaries_must_resolve_in_their_fragment_indexalias_summary_covering_at_least_one_item_must_have_max_source_endSealedIntervalKeystartseal_idinterval_indexinternal_error__entered_unreachable_codeRepositoryDeltaVersionDeltaInsertionIdis_basebounded___unbounded_is_invalidunbounded___unbounded_is_invalidderived_file_tree_entries_should_have_a_visible_ownerInodeIdordinalStartfragment_idEnd_,0x3b,0x109931598);
                    __RNvNtCs8Mbv00yxnRz_4core9panicking18panic_bounds_check(0,0,0x109931218);
                  }
                  if (v26 as u8) <= 0xff {
                    /* kuna: unstructured goto to label_105c428f8 */ panic!("kuna: unstructured goto to label_105c428f8");
                  }
                }
                else if (v4 != b'\0' && (v3 & 1 == 0)) {
                  /* kuna: unstructured goto to label_105c428f8 */ panic!("kuna: unstructured goto to label_105c428f8");
                }
              }
              else {
// label_105c428f8:
                v32 = v13;
                v116 = *(&mut v13[8] as *mut i64);
                v117 = *(&mut v13[0x10] as *mut u64);
                v118 = *(&mut v13[0x18] as *mut u64);
                v119._0_16_ = *(&mut v13[0x20] as *mut [u8; 16]);
                v120 = *(&mut v13[0x30] as *mut i64);
                v9._2_6_ = ((v17 as u64) >> 0x10) as [u8; 6];
                v9._1_1_ = ((v17 as u64) >> 8) as u8;
                v9._0_1_ = v17 as u8;
                v21 = ((v86 as u64) >> 8) as [u8; 7];
                v14 = v86 as u8;
                v113 = ((v88 as u64) >> 8) as [u8; 7];
                v112 = v88 as u8;
                v111 = ((v87 as u64) >> 0x20) as u32;
                v110 = v87 as u32;
                v114._0_16_ = v89._0_16_;
                v115._8_8_ = *(v13 as *mut u64);
                v115._0_8_ = v90;
                __RNvMs6_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB5_13FragmentIndexNtNtB7_5delta7DeltaIdNtNtB7_7storage16StorageAllocatorE23push_effective_seal_runB7_(v51,v15,v59,&mut v9);
                v17 = *(v32 as *mut u64);
                v86 = *(&mut v32[8] as *mut u64);
                v87 = *(&mut v32[0x10] as *mut u64);
                v88 = *(&mut v32[0x18] as *mut u64);
                v89._0_16_ = *(&mut v32[0x20] as *mut [u8; 16]);
                v90 = *(&mut v32[0x30] as *mut u64);
              }
            }
          }
        }
// label_105c42960:
        v55 = *v38;
        v9._2_6_ = (v55 >> 0x10) as [u8; 6];
        v9._1_1_ = (v55 >> 8) as u8;
        v9._0_1_ = v55 as u8;
        v21 = ((v38[1] as u64) >> 8) as [u8; 7];
        v14 = v38[1] as u8;
        v7._0_16_ = *(&mut v38[2] as *mut [u8; 16]);
        v113 = SUB167(v7._0_16_,9);
        v112 = SUB161(v7._0_16_,8);
        v111 = SUB164(v7._0_16_,4);
        v110 = SUB164(v7._0_16_,0);
        __RNvMs6_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB5_13FragmentIndexNtNtB7_5delta7DeltaIdNtNtB7_7storage16StorageAllocatorE23push_effective_seal_runB7_(v51,v15,&mut v9,v16);
// label_105c42984:
        v38 = &mut v38[0x13];
        v27 -= 0x98;
        if v27 == 0 {
          /* kuna: unstructured goto to label_105c42fac */ panic!("kuna: unstructured goto to label_105c42fac");
        }
        /* kuna: unstructured goto to label_105c42990 */ panic!("kuna: unstructured goto to label_105c42990");
      }
// label_105c42fac:
      if v17 as u8 != 0x2 {
        if v17 as u8 != 0x1 { // branch-flip
          if v46 != 0 {
            /* kuna: unstructured goto to label_105c43018 */ panic!("kuna: unstructured goto to label_105c43018");
          }
        }
        else if v46 != 0 {
          if v46 != 2 { // branch-flip
            v4 = v17._1_1_;
            v47 = a2[3][9];
            v26 = __RNvMs6_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB5_13FragmentIndexNtNtB7_5delta7DeltaIdNtNtB7_7storage16StorageAllocatorE25cmp_fragment_id_positionsB7_(v51,&mut v17 as u64 | 8,&mut a2[4]);
            if v26 & 0xff != 0 { // branch-flip
              if v26 as u32 & 0xff == 0xfe {
                __RNvNtCs8Mbv00yxnRz_4core6option13expect_failed(_stored_seal_boundaries_must_resolve_in_their_fragment_indexalias_summary_covering_at_least_one_item_must_have_max_source_endSealedIntervalKeystartseal_idinterval_indexinternal_error__entered_unreachable_codeRepositoryDeltaVersionDeltaInsertionIdis_basebounded___unbounded_is_invalidunbounded___unbounded_is_invalidderived_file_tree_entries_should_have_a_visible_ownerInodeIdordinalStartfragment_idEnd_,0x3b,0x109931598);
                __RNvNtCs8Mbv00yxnRz_4core9panicking18panic_bounds_check(0,0,0x109931218);
              }
              if (v26 as u8) <= 0xff {
                /* kuna: unstructured goto to label_105c43018 */ panic!("kuna: unstructured goto to label_105c43018");
              }
            }
            else if (v4 != b'\0' && (v47 & 1 == 0)) {
              /* kuna: unstructured goto to label_105c43018 */ panic!("kuna: unstructured goto to label_105c43018");
            }
          }
          else {
// label_105c43018:
            v116 = *(&mut v13[8] as *mut i64);
            v117 = *(&mut v13[0x10] as *mut u64);
            v118 = *(&mut v13[0x18] as *mut u64);
            v119._0_16_ = *(&mut v13[0x20] as *mut [u8; 16]);
            v120 = *(&mut v13[0x30] as *mut i64);
            v9._2_6_ = ((v17 as u64) >> 0x10) as [u8; 6];
            v9._1_1_ = ((v17 as u64) >> 8) as u8;
            v9._0_1_ = v17 as u8;
            v21 = ((v86 as u64) >> 8) as [u8; 7];
            v14 = v86 as u8;
            v113 = ((v88 as u64) >> 8) as [u8; 7];
            v112 = v88 as u8;
            v111 = ((v87 as u64) >> 0x20) as u32;
            v110 = v87 as u32;
            v114._0_16_ = v89._0_16_;
            v115._8_8_ = *(v13 as *mut u64);
            v115._0_8_ = v90;
            __RNvMs6_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB5_13FragmentIndexNtNtB7_5delta7DeltaIdNtNtB7_7storage16StorageAllocatorE23push_effective_seal_runB7_(v51,v15,v59,&mut v9);
          }
        }
      }
      v110 = 0;
      v126 = 0;
      v21 = SUB167(dat_106fe71f0,9);
      v14 = SUB161(dat_106fe71f0,8);
      v9._2_6_ = SUB166(dat_106fe71f0,2);
      v9._1_1_ = SUB161(dat_106fe71f0,1);
      v9._0_1_ = SUB161(dat_106fe71f0,0);
      v50 = __RNvXst_NtCs3D23YHuNlAj_7deltadb7storageINtB5_11StorageNodeINtNtCs2EvyNBZUBuT_17delta_collections5btree9BTreeNodeINtNtB7_4seal21IndexedSealedIntervalNtNtB7_5delta7DeltaIdENtB5_16StorageAllocatorEEINtNtBZ_9allocator4NodeBU_E3newB7_(&mut v9);
      v22._0_16_ = *v31;
      v91 = *((a0 as i64 + 0xd8) as *mut i64);
      v92 = *((a0 as i64 + 0xe0) as *mut i64);
      v93 = *((a0 as i64 + 0xe8) as *mut u64);
      *((v51 as i64 + 200) as *mut u64) = v50;
      *((v51 as i64 + 0xd0) as *mut u64) = 0;
      *((v51 as i64 + 0xe8) as *mut u64) = 0;
      if v65 != core::ptr::null_mut__ { // branch-flip
        v38 = v64;
      }
      else {
        if v69._0_8_ == 0 {
          __RNvNtCs8Mbv00yxnRz_4core9panicking18panic_bounds_check(0,0,0x109931218);
        }
        v38 = v15._8_8_ as *mut i64;
      }
      v10 = *v38;
      v27 = v38[3];
      v95 = ((v38[1] as u64) >> 8) as [u8; 7];
      v94 = v38[1] as u8;
      v97 = ((v38[2] as u64) >> 8) as [u8; 7];
      v96 = v38[2] as u8;
      v100 = (v27 >> 0x28) as [u8; 3];
      v99 = (v27 >> 8) as i32;
      v98 = v27 as u8;
      v101._0_16_ = *(&mut v38[4] as *mut [u8; 16]);
      v7._0_16_ = *(&mut v38[6] as *mut [u8; 16]);
      v8._0_16_ = *(&mut v38[8] as *mut [u8; 16]);
      v109._0_16_ = *(&mut v38[10] as *mut [u8; 16]);
      v108 = SUB163(v8._0_16_,0xd);
      v107 = SUB164(v8._0_16_,9);
      v106 = SUB168(v8._0_16_,1);
      v105 = SUB161(v8._0_16_,0);
      v104 = SUB167(v7._0_16_,9);
      v103 = SUB161(v7._0_16_,8);
      v102 = SUB168(v7._0_16_,0);
      if v22._8_8_ != 0 { // branch-flip
        if v93 != 0 {
          /* kuna: unstructured goto to label_105c434b4 */ panic!("kuna: unstructured goto to label_105c434b4");
        }
        v9._0_1_ = b'\0';
        v26 = v22 as u64 | 8;
      }
      else {
        v9._0_1_ = 0x1;
        if v93 == 0 {
          v9._0_1_ = 0x2;
        }
        v26 = v93;
      }
      v124 = 0;
      v112 = 2;
      v121 = 2;
      v122 = 0xff;
      v123 = v22;
      v9._2_6_ = 0;
      v9._1_1_ = 0;
      v21 = (v26 >> 8) as [u8; 7];
      v14 = v26 as u8;
      __RINvMsr_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB6_14BTreeCursorMutINtNtCs3D23YHuNlAj_7deltadb4seal21IndexedSealedIntervalNtNtB1c_5delta7DeltaIdEINtNtCs8Mbv00yxnRz_4core6option6OptionINtB1a_17SealedIntervalKeyB20_EENtNtB1c_7storage16StorageAllocatorE9seek_withB2Z_DINtB1a_19SealedBoundaryOrderB20_EEL_EB1c_(&mut v9,&mut v10,0,v51,0x109931098);
      v33 = v65;
      if v65 == core::ptr::null_mut__ {
// label_105c433ac:
        v16._8_8_ = v15._8_8_;
        v16._0_8_ = v15._8_8_;
        v70._8_8_ = v15._8_8_ + v69._0_8_ * 0x98;
        v70._0_8_ = v15._0_8_;
        v27 = v15._0_8_;
        if v69._0_8_ != 0 {
          __RNvMsr_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_14BTreeCursorMutINtNtCs3D23YHuNlAj_7deltadb4seal21IndexedSealedIntervalNtNtB1b_5delta7DeltaIdEINtNtCs8Mbv00yxnRz_4core6option6OptionINtB19_17SealedIntervalKeyB1Z_EENtNtB1b_7storage16StorageAllocatorE20extend_with_iteratorB1b_(&mut v9,v16,0x10992d178,v51,0x109931098);
          v27 = v70._0_8_;
        }
        if v27 != 0 {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v16._0_8_,v27 * 0x98,8);
        }
        v70._8_8_ = v92;
        v70._0_8_ = v91;
        v16._0_16_ = v22._0_16_;
        v71._0_8_ = v93;
        __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtCs2EvyNBZUBuT_17delta_collections5btree5BTreeINtNtCs3D23YHuNlAj_7deltadb4seal21IndexedSealedIntervalNtNtB1u_5delta7DeltaIdENtNtB1u_7storage16StorageAllocatorEEB1u_(v31);
        *v31 = v16._0_16_;
        *((a0 as i64 + 0xd8) as *mut [u8; 16]) = v70._0_16_;
        *((a0 as i64 + 0xe8) as *mut u64) = v71._0_8_;
        if v12 != core::ptr::null_mut__ {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v64,v12 as i64 * 0x98,8);
          return 0;
        }
        return 0;
      }
      v38 = v64;
      v28 = __RNvXss_NtCs3D23YHuNlAj_7deltadb7storageINtB5_11StorageNodeINtNtCs2EvyNBZUBuT_17delta_collections5btree9BTreeNodeNtNtB7_4seal14ObservedSealIdNtB5_16StorageAllocatorEENtNtNtCs8Mbv00yxnRz_4core3ops5deref5Deref5derefB7_(v123) as *mut u32;
      if v124 != 0 {
        v33 = &mut v38[v33 as i64 * 0x13 + -0x13] as *mut [u8; 16];
        v27 = (v124 as u64) << 3;
        v43 = v23;
        loop {
          v44 = &mut v43[1];
          v35 = *v43;
          v26 = v28[0x4c6] as u64;
          if *v28 & 1 != 0 {
            /* kuna: unstructured goto to label_105c431bc */ panic!("kuna: unstructured goto to label_105c431bc");
          }
          if v26 <= v35 {
            /* kuna: unstructured goto to label_105c434cc */ panic!("kuna: unstructured goto to label_105c434cc");
          }
          v28 = __RNvXss_NtCs3D23YHuNlAj_7deltadb7storageINtB5_11StorageNodeINtNtCs2EvyNBZUBuT_17delta_collections5btree9BTreeNodeNtNtB7_4seal14ObservedSealIdNtB5_16StorageAllocatorEENtNtNtCs8Mbv00yxnRz_4core3ops5deref5Deref5derefB7_(&mut v28[v35 * 2 + 0x4c8]) as *mut u32;
          v27 -= 8;
          v43 = v44;
          if !(v27 != 0) {
            break;
          }
        }
      }
      v7._0_16_ = __RNvNtCs8Mbv00yxnRz_4core9panicking5panic(0x1091c1ef0 as *mut u8,0x28,0x1099301e8);
      v26 = SUB168(v7._0_16_,8);
      v28 = SUB168(v7._0_16_,0);
      v35 = v36;
// label_105c431bc:
      if v35 < v26 {
        if v28[v35 * 0x26 + 0x4de] == v109._8_4_ {
          if *(&mut v28[v35 * 0x26 + 0x4d0] as *mut u8) == v101[0] {
            if *(&mut v28[v35 * 0x26 + 0x4d0] as *mut u8) == 0x1 {
              if ((*(&mut v28[v35 * 0x26 + 0x4dc] as *mut u8) != v109[0] || (*(&mut v28[v35 * 0x26 + 0x4d4] as *mut i64) != v102)) || (*(&mut v28[v35 * 0x26 + 0x4d6] as *mut u8) != v103)) {
                /* kuna: unstructured goto to label_105c432f4 */ panic!("kuna: unstructured goto to label_105c432f4");
              }
              if *(&mut v28[v35 * 0x26 + 0x4d6] as *mut u8) != b'\0' { // branch-flip
                if *((v28 as i64 + v35 * 0x98 + 0x1361) as *mut i64) != v106 || *((v28 as i64 + v35 * 0x98 + 0x1359) as *mut i64) != CONCAT17(v105,v104) {
                  /* kuna: unstructured goto to label_105c432f4 */ panic!("kuna: unstructured goto to label_105c432f4");
                }
              }
              else if (*((v28 as i64 + v35 * 0x98 + 0x1359) as *mut i64) != CONCAT17(v105,v104) || *((v28 as i64 + v35 * 0x98 + 0x1361) as *mut i64) != v106) || *((v28 as i64 + v35 * 0x98 + 0x1369) as *mut i32) != v107 {
                /* kuna: unstructured goto to label_105c432f4 */ panic!("kuna: unstructured goto to label_105c432f4");
              }
              if (*(&mut v28[v35 * 0x26 + 0x4d2] as *mut i64) != v101._8_8_ || (*((v28 as i64 + v35 * 0x98 + 0x1341) as *mut u8) != v101[1])) {
                /* kuna: unstructured goto to label_105c432f4 */ panic!("kuna: unstructured goto to label_105c432f4");
              }
            }
            if (*(&mut v28[v35 * 0x26 + 0x4c8] as *mut i64) == v10 && (*(&mut v28[v35 * 0x26 + 0x4ca] as *mut u8) == v94)) {
              if *(&mut v28[v35 * 0x26 + 0x4ca] as *mut u8) != b'\0' { // branch-flip
                if *((v28 as i64 + v35 * 0x98 + 0x1331) as *mut i64) != CONCAT17(v98,v97) || *((v28 as i64 + v35 * 0x98 + 0x1329) as *mut i64) != CONCAT17(v96,v95) {
                  /* kuna: unstructured goto to label_105c432f4 */ panic!("kuna: unstructured goto to label_105c432f4");
                }
              }
              else if (*((v28 as i64 + v35 * 0x98 + 0x1329) as *mut i64) != CONCAT17(v96,v95) || *((v28 as i64 + v35 * 0x98 + 0x1331) as *mut i64) != CONCAT17(v98,v97)) || *((v28 as i64 + v35 * 0x98 + 0x1339) as *mut i32) != v99 {
                /* kuna: unstructured goto to label_105c432f4 */ panic!("kuna: unstructured goto to label_105c432f4");
              }
              v16._0_16_ = *v33;
              v70._0_16_ = v33[1];
              v71._0_16_ = v33[2];
              v72._0_16_ = v33[3];
              v74 = SUB168(v33[4],8);
              v73 = SUB168(v33[4],0);
              v76 = SUB168(v33[5],8);
              v75 = SUB168(v33[5],0);
              __RINvMsr_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB6_14BTreeCursorMutINtNtCs3D23YHuNlAj_7deltadb4seal21IndexedSealedIntervalNtNtB1c_5delta7DeltaIdEINtNtCs8Mbv00yxnRz_4core6option6OptionINtB1a_17SealedIntervalKeyB20_EENtNtB1c_7storage16StorageAllocatorE11remove_withB2Z_EB1c_(&mut v9,v16,1,v51,0x109931098);
              /* kuna: unstructured goto to label_105c433ac */ panic!("kuna: unstructured goto to label_105c433ac");
            }
          }
        }
      }
// label_105c432f4:
      v50 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error3msgReECs3D23YHuNlAj_7deltadb(_effective_seal_run_disappeared_while_replacing_itseal_start_boundary_fragment_is_missingnon_root_path_must_follow_its_parent_directorynon_root_path_has_a_basenamesplit_prefixes_are_boundedassertion_failed__new_cap____lenassertion_failed__index___lenindex_exceeds_lengthfile_tree_should_have_a_root_directorycreated_entry_path_has_no_parentnon_root_entry_path_has_no_parentnon_root_entry_path_has_no_basenamerelocated_child_inode_not_foundrelocated_child_is_not_located_under_its_parentcoalesced_inodes_must_both_be_directorieslayoutChildEdgeKeyparent_inode_idchild_inode_idFragmentIdinsertion_idoffsetBoundedUnboundeddestination_and_source_slices_have_different_lengthsstored_seal_boundaries_must_resolve_in_their_fragment_indexalias_summary_covering_at_least_one_item_must_have_max_source_endSealedIntervalKeystartseal_idinterval_indexinternal_error__entered_unreachable_codeRepositoryDeltaVersionDeltaInsertionIdis_basebounded___unbounded_is_invalidunbounded___unbounded_is_invalidderived_file_tree_entries_should_have_a_visible_ownerInodeIdordinalStartfragment_idEnd_,0x31);
      __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtCs2EvyNBZUBuT_17delta_collections5btree5BTreeINtNtCs3D23YHuNlAj_7deltadb4seal21IndexedSealedIntervalNtNtB1u_5delta7DeltaIdENtNtB1u_7storage16StorageAllocatorEEB1u_(v22);
      if v15._0_8_ != 0 {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v15._8_8_,v15._0_8_ * 0x98,8);
      }
      if v12 != core::ptr::null_mut__ {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v64,v12 as i64 * 0x98,8);
      }
      return v50;
    }
    if v38 == core::ptr::null_mut__ {
      v11 = 0;
      v38 = (a0 as i64 + 0xd0) as *mut i64;
      /* kuna: unstructured goto to label_105c423b4 */ panic!("kuna: unstructured goto to label_105c423b4");
    }
    __RNvNtCs8Mbv00yxnRz_4core9panicking9panic_fmt(0x1091c1f18 as *mut u8,0x5b,0x10992fd68);
// label_105c434b4:
    __RNvNtCs8Mbv00yxnRz_4core9panicking9panic_fmt(0x1091c1f18 as *mut u8,0x5b,0x10992c5c0);
    v26 = v29;
    v35 = v37;
// label_105c434cc:
    __RNvNtCs8Mbv00yxnRz_4core9panicking18panic_bounds_check(v35,v26,0x1099301d0);
  }
  else {
    v4 = (*a2)[1];
    v47 = a2[3][9];
    v42 = (v47 as u64) as *mut i64;
    v26 = __RNvMs6_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB5_13FragmentIndexNtNtB7_5delta7DeltaIdNtNtB7_7storage16StorageAllocatorE25cmp_fragment_id_positionsB7_(a0,&mut (*a2)[8],&mut a2[4]);
    v46 = v62;
    if v26 & 0xff == 0 {
      if v4 == b'\0' {
        if v47 & 1 == 0 {
          return 0;
        }
        /* kuna: unstructured goto to label_105c42380 */ panic!("kuna: unstructured goto to label_105c42380");
      }
      if v47 & 1 != 0 {
        return 0;
      }
      /* kuna: unstructured goto to label_105c4234c */ panic!("kuna: unstructured goto to label_105c4234c");
    }
    if v26 as u32 & 0xff != 0xfe {
      if 0x1 <= (v26 as u8) {
        /* kuna: unstructured goto to label_105c42380 */ panic!("kuna: unstructured goto to label_105c42380");
      }
      if v26 as u8 == b'\0' {
        return 0;
      }
      /* kuna: unstructured goto to label_105c4234c */ panic!("kuna: unstructured goto to label_105c4234c");
    }
  }
  __RNvNtCs8Mbv00yxnRz_4core6option13expect_failed(_stored_seal_boundaries_must_resolve_in_their_fragment_indexalias_summary_covering_at_least_one_item_must_have_max_source_endSealedIntervalKeystartseal_idinterval_indexinternal_error__entered_unreachable_codeRepositoryDeltaVersionDeltaInsertionIdis_basebounded___unbounded_is_invalidunbounded___unbounded_is_invalidderived_file_tree_entries_should_have_a_visible_ownerInodeIdordinalStartfragment_idEnd_,0x3b,0x109931598);
  __RNvNtCs8Mbv00yxnRz_4core9panicking18panic_bounds_check(0,0,0x109931218);
}