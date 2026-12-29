// Kuna 1.906 unsafe Rust pseudocode, not original or necessarily buildable source.
// Binary SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// Address: 0x101ce291c
// Symbol: __RNvMsf_NtCs3D23YHuNlAj_7deltadb13worktree_textINtB5_16WorktreeTextFileNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE22materialize_with_blobsCsf6Ugp14WWaS_9delta_app
// Demangled: <deltadb::worktree_text::WorktreeTextFile<delta_collections::allocator::ArcAllocator>>::materialize_with_blobs

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMsf_NtCs3D23YHuNlAj_7deltadb13worktree_textINtB5_16WorktreeTextFileNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE22materialize_with_blobsCsf6Ugp14WWaS_9delta_app(mut a0: *mut u64, mut a1: i64, mut a2: *mut i64, mut a3: u64) // return-dupe x2
{
  let mut v1: u64; // stack - 0x210 | stack - 0x6c8 | x8 | x9
  let mut v2: i64; // x21
  let mut v3: u32; // w8
  let mut v4: u16; // tmp
  let mut v5: u8; // w14
  let mut v6: [u8; 16]; // d1 | q1 | stack - 0x400 | stack - 0x420 | stack - 0x438 | stack - 0x440 | stack - 0x460
  let mut v7: [u8; 16]; // q1 | stack - 0x3e0 | stack - 0x438 | stack - 0x440
  let mut v8: [u8; 16]; // stack - 0x3e8 | x1:x0
  let mut v9: u8; // stack - 0x428 | w23 | w9
  let mut v10: u64; // stack - 0x210 | stack - 0x6e8 | x9
  let mut v11: u64; // stack - 0x208 | stack - 0x6d8 | x11 | x9
  let mut v12: *mut i64; // stack - 0x648 | x8
  let mut v13: [u8; 8]; // q0 | ram 0x107dcf910 | stack - 0x3b0 | stack - 0x3c0 | stack - 0x3cf | stack - 0x3d0 | stack - 0x3f0 | stack - 0x450 | x8
  let mut v14: [u8; 16]; // q0 | stack - 0x208 | stack - 0x210 | stack - 0x450 | stack - 0x6c0 | stack - 0x6c8 | stack - 0x6d8 | stack - 0x6e8 | x0 | x10 | x11 | x8 | x9
  let mut v15: [u8; 16]; // q0 | stack - 0x220 | stack - 0x230 | stack - 0x3d0 | stack - 0x3f0 | stack - 0x450 | x0 | x25 | x8
  let mut v16: *mut i64; // stack - 0x518 | x0 | x19 | x8
  let mut v17: *mut i64; // stack - 0x4c8 | stack - 0x6a0 | x1 | x22
  let mut v18: *mut *mut i64; // stack - 0x4d0 | x9
  let mut v19: [u8; 13]; // stack - 0x4f0
  let mut v20: *mut *mut i64; // stack - 0x4c0 | x9
  let mut v21: [u8; 16]; // q0 | stack - 0x410 | stack - 0x430 | stack - 0x450 | stack - 0x470
  let mut v22: [u8; 7]; // stack - 0x427 | stack - 0x467
  let mut v23: [u64; 2]; // stack - 0x488
  let mut v24: i64; // stack - 0x4a0 | x8
  let mut v25: u64; // stack - 0x218 | stack - 0x220 | stack - 0x230 | x0 | x25
  let mut v26: *mut i64; // stack - 0x510 | x25 | x8
  let mut v27: *mut i64; // d0 | stack - 0x508 | stack - 0x530 | x8
  let mut v28: *mut i64; // stack - 0x640 | x8
  let mut v29: [*mut i64; 2]; // stack - 0x638 | x8
  let mut v30: *mut i64; // stack - 0x620 | x8
  let mut v31: *mut i64; // stack - 0x618 | x8
  let mut v32: [*mut i64; 2]; // stack - 0x610 | x8
  let mut v33: *mut i64; // stack - 0x5f8 | x8
  let mut v34: *mut i64; // stack - 0x5f0 | x8
  let mut v35: [*mut i64; 2]; // stack - 0x5e8 | x8
  let mut v36: [u8; 40]; // stack - 0x5d0
  let mut v37: *mut i64; // stack - 0x5a8 | x8
  let mut v38: *mut i64; // stack - 0x5a0 | x8
  let mut v39: [*mut i64; 2]; // stack - 0x598 | x8
  let mut v40: [u8; 40]; // stack - 0x580
  let mut v41: *mut i64; // stack - 0x558 | x8
  let mut v42: *mut i64; // stack - 0x550 | x8
  let mut v43: [*mut i64; 2]; // stack - 0x548 | x8
  let mut v44: bool; // tmpzr | w8 | zr
  let mut v45: bool; // tmpzr | zr
  let mut v46: i32; // w0 | w8
  let mut v47: *mut i64; // stack - 0x3d0 | stack - 0x510 | stack - 0x518 | x0 | x25 | x8
  let mut v48: *mut u64; // x0 | x13 | x19 | x20 | x8
  let mut v49: u64; // stack - 0x218 | stack - 0x220 | stack - 0x230 | stack - 0x3f0 | x0 | x25
  let mut v50: i64; // stack - 0x678 | x0 | x10 | x25 | x28 | x8 | x9
  let mut v51: *mut u8; // x0
  let mut v52: u8; // w8
  let mut v53: i64; // stack - 0x208 | stack - 0x4f8 | stack - 0x6c0 | tmp_ldxn | x0 | x10 | x19 | x20 | x8
  let mut v54: *mut u64; // stack - 0x6a8 | x8
  let mut v55: i64; // x1 | x20 | x8
  let mut v56: i64; // stack - 0x660 | x24 | x8
  let mut v57: i64; // stack - 0x678 | x28 | x8
  let mut v58: i64; // x8
  let mut v59: i64; // x8
  let mut v60: u64; // stack - 0x3b0 | stack - 0x3c0 | x1 | x12 | x23 | x25 | x8 | x9
  let mut v61: *mut *const (); // pc | x8
  let mut v62: *mut i64; // stack - 0x518 | x19 | x8
  let mut v63: i64; // stack - 0x200 | stack - 0x6b0 | tmp_ldxn | x1 | x19 | x20 | x21 | x22 | x8 | x9
  let mut v64: u64; // stack - 0x3c8 | stack - 0x430 | stack - 0x650 | stack - 0x658 | x10 | x20 | x21 | x23 | x24 | x8 | x9
  let mut v65: i64; // stack - 0x3c0 | stack - 0x490 | stack - 0x660 | x0 | x10 | x19 | x24 | x8
  let mut v66: u64; // stack - 0x650 | x10 | x12 | x13 | x20 | x21 | x22 | x23 | x24 | x8 | x9
  let mut v67: *mut u64; // stack - 0x680 | x11
  let mut v68: u64; // x11 | x22 | x8
  let mut v69: u64; // x1 | x11 | x12 | x14 | x9
  let mut v70: *mut u64; // x13 | x19 | x20 | x8
  let mut v71: u64; // x14
  let mut v72: *mut u64; // x20
  let mut v73: i64; // x20 | x26
  let mut v74: u8; // w13 | w14 | w27 | w8
  let mut v75: *mut (); // x27
  let mut v76: u64; // stack - 0x3c8 | stack - 0x658 | x10 | x24 | x9
  let mut v77: u64; // stack - 0x650 | x10 | x20 | x8 | x9
  let mut v78: i64; // stack - 0x628 | x0 | x19
  let mut v79: i64; // stack - 0x600 | x0 | x19
  let mut v80: i64; // stack - 0x5d8 | x0 | x19
  let mut v81: i64; // stack - 0x588 | x0 | x19
  let mut v82: i64; // stack - 0x538 | x0 | x19
  let mut v83: i64; // stack - 0x4f8 | stack - 0x520 | x8 | x9
  let mut v84: u64; // q0 | stack - 0x500 | stack - 0x528
  let mut v85: i64; // stack - 0x4f8 | stack - 0x520 | x0 | x20 | x8 | x9
  let mut v86: [u8; 3]; // stack - 0x4e3
  let mut v87: [u8; 5]; // stack - 0x4e0
  let mut v88: *mut *mut *mut i64; // stack - 0x4b8 | x9
  let mut v89: *mut u8; // stack - 0x4b0 | x9
  let mut v90: u64; // stack - 0x4a8 | stack - 0x690 | x2 | x9
  let mut v91: i64; // stack - 0x498 | x8 | x9
  let mut v92: i64; // stack - 0x490 | x19 | x8
  let mut v93: u64; // stack - 0x478
  let mut v94: u64; // stack - 0x430 | stack - 0x470 | x9
  let mut v95: u8; // stack - 0x428 | stack - 0x468 | w9
  let mut v96: [u8; 7]; // stack - 0x427 | stack - 0x467
  let mut v97: u8; // stack - 0x420 | stack - 0x460
  let mut v98: u64; // stack - 0x41f | stack - 0x45f | x11 | x9
  let mut v99: u32; // stack - 0x417 | stack - 0x457 | w9
  let mut v100: [u8; 3]; // stack - 0x413 | stack - 0x453
  let mut v101: [u8; 16]; // q0 | stack - 0x3f0 | stack - 0x430 | stack - 0x450 | stack - 0x470
  let mut v102: u64; // d1 | stack - 0x440
  let mut v103: u64; // q1 | stack - 0x438
  let mut v104: u64; // stack - 0x430 | stack - 0x470 | x20 | x9
  let mut v105: u8; // stack - 0x428 | stack - 0x468 | w23 | w9
  let mut v106: u8; // stack - 0x420 | stack - 0x460
  let mut v107: u64; // stack - 0x41f | stack - 0x45f | x11 | x9
  let mut v108: u32; // stack - 0x417 | stack - 0x457 | w9
  let mut v109: [u8; 3]; // stack - 0x413 | stack - 0x453
  let mut v110: u64; // stack - 0x3c8 | stack - 0x658 | x10 | x24 | x8 | x9
  let mut v111: [u8; 16]; // q0 | q1 | stack - 0x3b0 | stack - 0x3b8 | stack - 0x3c0 | stack - 0x3d0 | stack - 0x438 | stack - 0x440 | x1 | x8 | x9
  let mut v112: [u8; 16]; // q0 | stack - 0x3b0 | stack - 0x3c0 | stack - 0x3d0 | stack - 0x668 | stack - 0x670 | stack - 0x688 | x1 | x8
  let mut v113: u32; // stack - 0x3a0
  let mut v114: *mut u8; // stack - 0x2b0 | x8
  let mut v115: u64; // stack - 0x218 | stack - 0x220 | stack - 0x230 | stack - 0x3f0 | x0 | x25
  let mut v116: u64; // stack - 0x228 | x1 | x27
  let mut v117: u64; // stack - 0x218 | stack - 0x220 | stack - 0x230 | stack - 0x3f0 | x0 | x25
  let mut v118: [u8; 16]; // q1 | stack - 0x200 | stack - 0x438 | stack - 0x440 | stack - 0x6b0 | x1 | x10 | x19 | x22 | x8
  
  __RNvXs2_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB5_13FragmentIndexNtNtB7_5delta7DeltaIdNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorENtNtCs8Mbv00yxnRz_4core5clone5Clone5cloneCsf6Ugp14WWaS_9delta_app(&mut v12);
  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
  v47 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x17b0,8) as *mut i64;
  if v47 == core::ptr::null_mut__ {
    __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x17b0); // return-dupe, warn: funcboundflow: fall-through reached the next function entry; truncating flow here
  }
  *v47 = 1;
  v47[1] = 1;
  v47[2] = dat_106fe71f0;
  v47[3] = dat_106fe71f8;
  *(&mut v47[4] as *mut u32) = 0;
  *(&mut v47[0xe5] as *mut u32) = 0;
  v16 = v47;
  v26 = core::ptr::null_mut__;
  v85 = 0;
  v3 = *((*a2 + 0x20) as *mut u32);
  v113 = 0;
  v13._0_16_ = ZEXT816(0);
  v111._0_16_ = v13._0_16_; // branch-flip
  v112._0_16_ = v13._0_16_;
  if v3 != 0 {
    v53 = v3 as u64 * 0x38;
    v63 = *a2 + 0x28;
    loop {
      v55 = v63 + 0x38;
      __RNvXsn_NtCs3D23YHuNlAj_7deltadb4ropeNtB5_12ChunkSummaryNtNtCs2EvyNBZUBuT_17delta_collections5btree7Summary10add_assign(v13,v63,1);
      v53 -= 0x38;
      v63 = v55;
      if !(v53 != 0) {
        break;
      }
    }
    v15._0_8_ = v13._0_8_;
    v63 = *((a1 + 0x120) as *mut i64);
    v53 = *((a1 + 0x138) as *mut i64);
    v47 = v16;
  }
  else {
    v8._8_8_ = 0;
    v8._0_8_ = v15._8_8_;
    v15._0_16_ = v8._0_16_ << 0x40;
    v63 = *((a1 + 0x120) as *mut i64);
    v53 = *((a1 + 0x138) as *mut i64);
    v47 = v16;
  }
  if v63 != 0 { // branch-flip
    if v53 != 0 {
      __RNvNtCs8Mbv00yxnRz_4core9panicking9panic_fmt(_a_B_tree_cannot_use_both_parent_tracker_kindsinternal_error__entered_unreachable_code__ascend_to_only_finds_internal_nodes_,0x5b,0x1095e9328); // return-dupe
      __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x17b0);
    }
    v14._0_8_ = 0;
    v53 = a1 + 0x120;
  }
  else {
    v14._0_8_ = 1;
    if v53 == 0 {
      v14._0_8_ = 2;
    }
    v16 = v47;
  }
  v118._8_4_ = 0;
  v118._0_8_ = a1 + 0x118;
  v14._8_8_ = v53;
  __RNvMsp_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_11BTreeCursorINtNtCs3D23YHuNlAj_7deltadb14fragment_index8FragmentNtNtB18_5delta7DeltaIdEuNtNtB7_9allocator12ArcAllocatorE13seek_to_startCsf6Ugp14WWaS_9delta_app(v14);
  memcpy(v13,v14,0x120);
  v114 = v15;
  __RNvXNtNtCshxvaOLs88l5_5alloc3vec14spec_from_iterINtB4_3VecINtNtCs3D23YHuNlAj_7deltadb14fragment_index20VisibleFragmentRangeNtNtBZ_5delta7DeltaIdEEINtB2_12SpecFromIterBU_INtNtNtNtCs8Mbv00yxnRz_4core4iter8adapters10filter_map9FilterMapINtNtNtB2O_7sources7from_fn6FromFnNCNvMso_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB4p_5BTreeINtBX_8FragmentB1X_ENtNtB4r_9allocator12ArcAllocatorE4iter0ENCNvMs6_BX_INtBX_13FragmentIndexB1X_B5B_E23visible_fragment_ranges0EE9from_iterCsf6Ugp14WWaS_9delta_app(v14,v13);
  v11 = v14._8_8_;
  v10 = v14._0_8_;
  if v118._0_8_ != 0 {
    v54 = (v14._8_8_ + v118._0_8_ * 7 * 8) as *mut u64;
    v44 = *((a1 + 0x238) as *mut i64) != 0;
    v53 = *((a1 + 0x250) as *mut i64);
    if v44 {
      v53 = a1 + 0x238;
    }
    v45 = *((a1 + 0x250) as *mut i64) == 0;
    v1 = 1;
    if v45 {
      v1 = 2;
    }
    v63 = a1 + 0x230;
    v55 = *((a1 + 600) as *mut i64);
    v56 = *((a1 + 0x2d0) as *mut i64);
    v57 = *((a1 + 0x2d8) as *mut i64);
    v58 = *((a1 + 0x280) as *mut i64);
    v59 = *((a1 + 0x2a8) as *mut i64);
    if *((a1 + 0x238) as *mut i64) != 0 {
      v1 = 0;
    }
    v67 = v14._8_8_ as *mut u64;
    while  {
      v74 = *(&mut v67[6] as *mut u8);
      v74 != 2
    } {
      v76 = v67[1];
      v19._0_13_ = SUB1613(*((a1 + 0x310) as *mut [u8; 16]),0);
      v87 = ((*((a1 + 0x31d) as *mut u64) as u64) >> 0x18) as [u8; 5];
      v86 = *((a1 + 0x31d) as *mut u64) as [u8; 3];
      v18 = &mut v16;
      v20 = &mut v17;
      v88 = &mut v18;
      v89 = v19;
      v77 = *v67 + v76;
      v17 = a2;
      v90 = a3;
      if CARRY8(*v67,v76) {
        __RNvMs2_NtCs82bWklYMk3w_3std9backtraceNtB5_9Backtrace7capture(v13);
        v47 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error9constructINtNtB5_7wrapper12DisplayErrorReEECsf6Ugp14WWaS_9delta_app(_merge_insertion_range_overflowed_,0x20,v13) as *mut i64;
// label_101ce341c:
        v61 = *((*v47 + 0x20) as *mut *mut *const ());
        v13._0_16_ = dat_107dcf910;
        if (*v61)(v47,v13) == 0 {
          if v10 != 0 {
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v11,v10 * 0x38,8);
          }
          v53 = *v16;
          *v16 = v53 + -1;
          LORelease();
          if v53 == 1 {
            DataMemoryBarrier(2,1);
            __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtCs2EvyNBZUBuT_17delta_collections5btree9BTreeNodeNtNtCs3D23YHuNlAj_7deltadb5chunk9RopeChunkNtNtBL_9allocator12ArcAllocatorEE9drop_slowB1C_(&mut v16);
          }
          if v26 != core::ptr::null_mut__ {
            v53 = *v26;
            *v26 = v53 + -1;
            LORelease();
            if v53 == 1 {
              DataMemoryBarrier(2,1);
              __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map14CowHashMapNodeNtNtBL_5btree11BTreeNodeIdB1M_NtNtBL_9allocator12ArcAllocatorEE9drop_slowCs3D23YHuNlAj_7deltadb(&mut v26);
            }
            v53 = *v27;
            *v27 = v53 + -1;
            LORelease();
            if v53 == 1 {
              DataMemoryBarrier(2,1);
              __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map14CowHashMapNodeuNtNtBL_5btree11BTreeNodeIdNtNtBL_9allocator12ArcAllocatorEE9drop_slowCs3D23YHuNlAj_7deltadb(&mut v27);
            }
          }
          v53 = v85;
          if v85 != 0 {
            __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtCs2EvyNBZUBuT_17delta_collections13cow_btree_map11CowBTreeMapNtNtBG_5btree11BTreeNodeIdB1F_NtNtBG_9allocator12ArcAllocatorEECsf6Ugp14WWaS_9delta_app(v85);
            v62 = *(((v53 + 0x28) as *mut u64) as *mut *mut i64);
            v63 = *v62;
            *v62 = v63 + -1;
            LORelease();
            if v63 == 1 {
              DataMemoryBarrier(2,1);
              __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtCs2EvyNBZUBuT_17delta_collections5btree9BTreeNodeINtNtBL_13cow_btree_map16CowBTreeMapEntryuNtBJ_11BTreeNodeIdENtNtBL_9allocator12ArcAllocatorEE9drop_slowCs3D23YHuNlAj_7deltadb((v53 + 0x28) as *mut u64);
            }
            v62 = *(((v53 + 0x30) as *mut u64) as *mut *mut i64);
            if v62 != core::ptr::null_mut__ {
              v63 = *v62;
              *v62 = v63 + -1;
              LORelease();
              if v63 == 1 {
                DataMemoryBarrier(2,1);
                __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map14CowHashMapNodeNtNtBL_5btree11BTreeNodeIdB1M_NtNtBL_9allocator12ArcAllocatorEE9drop_slowCs3D23YHuNlAj_7deltadb((v53 + 0x30) as *mut u64);
              }
              v62 = *(((v53 + 0x38) as *mut u64) as *mut *mut i64);
              v63 = *v62;
              *v62 = v63 + -1;
              LORelease();
              if v63 == 1 {
                DataMemoryBarrier(2,1);
                __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map14CowHashMapNodeuNtNtBL_5btree11BTreeNodeIdNtNtBL_9allocator12ArcAllocatorEE9drop_slowCs3D23YHuNlAj_7deltadb((v53 + 0x38) as *mut u64);
              }
            }
            v63 = *((v53 + 0x48) as *mut i64);
            if v63 != 0 {
              __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtCs2EvyNBZUBuT_17delta_collections5btree20OrderedParentTrackerINtNtBG_13cow_btree_map16CowBTreeMapEntryuNtBE_11BTreeNodeIdENtNtBG_9allocator12ArcAllocatorEECsf6Ugp14WWaS_9delta_app(v63);
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v63,0x58,8);
            }
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v53,0x58,8);
          }
          /* kuna: unstructured goto to label_101ce37b0 */ panic!("kuna: unstructured goto to label_101ce37b0");
        }
        v13._0_8_ = v47 as [u8; 8];
        __RNvXs4_NtCs6SvTSpOxgPN_6anyhow5errorNtB7_5ErrorNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(v13);
      }
      else {
        v101._0_16_ = *(&mut v67[2] as *mut [u8; 16]);
        v102 = v67[4];
        v103 = v67[5];
        v24 = 0;
        v91 = 8;
        v92 = 0;
        v23[0] = 0;
        v93 = 0;
// label_101ce2bcc:
        if v74 != 2 {
          if v77 < v76 {
            v47 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error3msgReECsf6Ugp14WWaS_9delta_app(_selected_backing_range_is_reversedmerge_insertion_recipe_does_not_cover_its_fragment_rangemerge_insertion_recipe_length_overflowed________base_n________incoming_n_nselected_marker_range_splits_a_UTF_8_charactermerge_insertion_dependency_range_overflowedmerge_insertion_blob_range_overflowedmerge_insertion_inline_range_is_missingmerge_insertion_inline_range_overflowedselected_merge_inline_range_is_not_valid_UTF_8merge_insertion_range_overflowed_,0x22) as *mut i64;
            __RNvXNtNtNtCshxvaOLs88l5_5alloc11collections5btree3mapINtB2_8BTreeMapNtNtCs3D23YHuNlAj_7deltadb5delta7DeltaIdNtNtB4_7set_val9SetValZSTENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCsf6Ugp14WWaS_9delta_app(v23);
            /* kuna: unstructured goto to label_101ce3530 */ panic!("kuna: unstructured goto to label_101ce3530");
          }
          if v74 & 1 != 0 {
            v13._0_8_ = (SUB168(v13._0_16_,1) << 8) as [u8; 8];
            v65 = 0;
            if v76 <= v77 {
              v65 = v77 - v76;
            }
            v110 = v76;
            v111._0_8_ = v65;
            v47 = __RNvXs1_NtNtNtCs8Mbv00yxnRz_4core3ops8function5implsQNCINvMs7_NtCs3D23YHuNlAj_7deltadb13worktree_textINtBX_14InsertionStoreNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE18visit_range_chunksNCNvBT_20append_range_to_rope0E0INtB7_5FnMutTNtBX_22ResolvedInsertionRangeEE8call_mutCsf6Ugp14WWaS_9delta_app(&mut v20,v13) as *mut i64;
// label_101ce2c18:
            v74 = 2;
            if v47 != core::ptr::null_mut__ {
              /* kuna: unstructured goto to label_101ce33f0 */ panic!("kuna: unstructured goto to label_101ce33f0");
            }
            /* kuna: unstructured goto to label_101ce2bcc */ panic!("kuna: unstructured goto to label_101ce2bcc");
          }
          v6._8_8_ = v103;
          v6._0_8_ = v102;
          v96 = SUB167(v101._0_16_,9);
          v95 = SUB161(v101._0_16_,8);
          v94 = SUB168(v101._0_16_,0);
          v100 = (v103 >> 0x28) as [u8; 3];
          v99 = (v103 >> 8) as u32;
          v98 = SUB168(v6._0_16_,1);
          v97 = v102 as u8;
          v21._0_16_ = v101._0_16_;
          v112._8_8_ = 0;
          v112._0_8_ = v55 + 0x10;
          v110._0_1_ = 2;
          v104 = v94;
          v105 = v95;
          v22 = v96;
          v106 = v97;
          v107 = v98;
          v108 = v99;
          v109 = v100;
          v48 = __RINvMso_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB6_5BTreeNtNtCs3D23YHuNlAj_7deltadb13worktree_text20InsertionExtentEntryNtNtB8_9allocator12ArcAllocatorE12find_iterateKb1_NCINvB2_3getINtNtCs8Mbv00yxnRz_4core6option6OptionNtNtB11_5delta7DeltaIdEE0EB11_(0,v13,v21) as *mut u64;
          v9 = v105;
          v64 = v104;
          if ((v48 != core::ptr::null_mut__ && (*v48 == v104)) && (*(&mut v48[1] as *mut u8) == v105)) {
            if *(&mut v48[1] as *mut u8) != b'\0' { // branch-flip
              if *((v48 as i64 + 0x11) as *mut u64) != v107 || *((v48 as i64 + 9) as *mut i64) != CONCAT17(v106,v22) {
                /* kuna: unstructured goto to label_101ce2d0c */ panic!("kuna: unstructured goto to label_101ce2d0c");
              }
            }
            else {
              v60 = (*((v48 as i64 + 9) as *mut u64) & 0xff00ff00ff00ff00) >> 8 | (*((v48 as i64 + 9) as *mut u64) & 0xff00ff00ff00ff) << 8;
              v60 = (v60 & 0xffff0000ffff0000) >> 0x10 | (v60 & 0xffff0000ffff) << 0x10;
              v68 = v60 >> 0x20 | v60 << 0x20;
              v60 = (CONCAT17(v106,v22) & 0xff00ff00ff00ff00) >> 8 | (v22 as u64 & 0xff00ff00ff00ff) << 8;
              v60 = (v60 & 0xffff0000ffff0000) >> 0x10 | (v60 & 0xffff0000ffff) << 0x10;
              v60 = v60 >> 0x20 | v60 << 0x20;
              if v68 == v60 {
                v60 = (*((v48 as i64 + 0x11) as *mut u64) & 0xff00ff00ff00ff00) >> 8 | (*((v48 as i64 + 0x11) as *mut u64) & 0xff00ff00ff00ff) << 8;
                v60 = (v60 & 0xffff0000ffff0000) >> 0x10 | (v60 & 0xffff0000ffff) << 0x10;
                v68 = v60 >> 0x20 | v60 << 0x20;
                v60 = (v107 & 0xff00ff00ff00ff00) >> 8 | (v107 & 0xff00ff00ff00ff) << 8;
                v60 = (v60 & 0xffff0000ffff0000) >> 0x10 | (v60 & 0xffff0000ffff) << 0x10;
                v60 = v60 >> 0x20 | v60 << 0x20;
                if v68 == v60 {
                  v3 = (*((v48 as i64 + 0x19) as *mut u32) & 0xff00ff00) >> 8 | (*((v48 as i64 + 0x19) as *mut u32) & 0xff00ff) << 8;
                  v68 = (v3 >> 0x10 | v3 << 0x10) as u64;
                  v3 = (v108 & 0xff00ff00) >> 8 | (v108 & 0xff00ff) << 8;
                  v60 = (v3 >> 0x10 | v3 << 0x10) as u64;
                  if v68 == v60 {
                    /* kuna: unstructured goto to label_101ce2c94 */ panic!("kuna: unstructured goto to label_101ce2c94");
                  }
                }
              }
              v46 = 1;
              if v68 < v60 {
                v46 = -1;
              }
              if v46 != 0 {
                /* kuna: unstructured goto to label_101ce2d0c */ panic!("kuna: unstructured goto to label_101ce2d0c");
              }
            }
// label_101ce2c94:
            v70 = &mut v48[4];
            v64 = v48[5];
// label_101ce2de8:
            if v77 <= v64 {
              v7._8_8_ = v103;
              v7._0_8_ = v102;
              v112._8_8_ = 0;
              v112._0_8_ = v58 + 0x10;
              v110._0_1_ = 2;
              v15._0_16_ = v101._0_16_;
              v65 = __RINvMso_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB6_5BTreeNtNtCs3D23YHuNlAj_7deltadb13worktree_text26RetainedInsertionRunsEntryNtNtB8_9allocator12ArcAllocatorE12find_iterateKb1_NCINvB2_3getINtNtCs8Mbv00yxnRz_4core6option6OptionNtNtB11_5delta7DeltaIdEE0EB11_(0,v13,v15);
              if v65 != 0 {
                if v76 < v77 {
                  v50 = *((v65 + 0x28) as *mut i64);
                  v48 = (*((v65 + 0x20) as *mut i64) + 0x10) as *mut u64;
                  v70 = v48;
                  v64 = v76;
                  loop {
                    loop {
                      v72 = v70;
                      if v72 == &mut v48[v50 * 3] {
                        /* kuna: unstructured goto to label_101ce2dec */ panic!("kuna: unstructured goto to label_101ce2dec");
                      }
                      v68 = *v72;
                      v60 = v72[2] + v68;
                      if CARRY8(v72[2],v68) {
                        /* kuna: unstructured goto to label_101ce2dec */ panic!("kuna: unstructured goto to label_101ce2dec");
                      }
                      v70 = &mut v72[3];
                      if !(v60 <= v64) {
                        break;
                      }
                    }
                    if v64 < v68 {
                      /* kuna: unstructured goto to label_101ce2dec */ panic!("kuna: unstructured goto to label_101ce2dec");
                    }
                    v66 = v77;
                    if v60 <= v77 {
                      v66 = v60;
                    }
                    v69 = v72[1] + (v64 - v68);
                    if (CARRY8(v72[1],v64 - v68) || (CARRY8(v69,v66 - v64))) {
                      /* kuna: unstructured goto to label_101ce2dec */ panic!("kuna: unstructured goto to label_101ce2dec");
                    }
                    v8._0_16_ = __RNvMs1_NtCs3D23YHuNlAj_7deltadb4ropeINtB5_4RopeNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE27checked_char_boundary_rangeCsf6Ugp14WWaS_9delta_app(v63,v69,v69 + (v66 - v64),0x1095efd48);
                    v49 = SUB168(v8._0_16_,0);
                    v25 = v49;
                    if !v45 && v44 {
                      __RNvNtCs8Mbv00yxnRz_4core9panicking9panic_fmt(_a_B_tree_cannot_use_both_parent_tracker_kindsinternal_error__entered_unreachable_code__ascend_to_only_finds_internal_nodes_,0x5b,0x1095e9328);
                      __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x17b0);
                    }
                    v118._8_4_ = 0;
                    v118._0_8_ = v63;
                    v14._8_8_ = v53;
                    v14._0_8_ = v1;
                    __RINvMsp_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB6_11BTreeCursorNtNtCs3D23YHuNlAj_7deltadb5chunk9RopeChunkjNtNtB8_9allocator12ArcAllocatorE12seek_forwardjECsf6Ugp14WWaS_9delta_app(v14,&mut v25,1);
                    memcpy(v13,v14,0x1a0);
                    v115 = v49;
                    v116 = SUB168(v8._0_16_,8);
                    v117 = v49;
                    loop {
                      v8._0_16_ = __RNvXsc_NtCs3D23YHuNlAj_7deltadb4ropeINtB5_15RopeSliceChunksNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorENtNtNtNtCs8Mbv00yxnRz_4core4iter6traits8iterator8Iterator4nextCsf6Ugp14WWaS_9delta_app(v13);
                      if SUB168(v8._0_16_,0) == 0 {
                        break;
                      }
                      v14[0] = 2;
                      v14._8_8_ = SUB168(v8._0_16_,0);
                      v118._0_8_ = SUB168(v8._0_16_,8);
                      v47 = __RNvXs1_NtNtNtCs8Mbv00yxnRz_4core3ops8function5implsQNCINvMs7_NtCs3D23YHuNlAj_7deltadb13worktree_textINtBX_14InsertionStoreNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE18visit_range_chunksNCNvBT_20append_range_to_rope0E0INtB7_5FnMutTNtBX_22ResolvedInsertionRangeEE8call_mutCsf6Ugp14WWaS_9delta_app(&mut v20,v14) as *mut i64;
                      if v47 != core::ptr::null_mut__ {
                        /* kuna: unstructured goto to label_101ce34e8 */ panic!("kuna: unstructured goto to label_101ce34e8");
                      }
                    }
                    v64 = v66;
                    if !(v60 < v77) {
                      break;
                    }
                  }
                }
                v74 = 2;
                /* kuna: unstructured goto to label_101ce2bcc */ panic!("kuna: unstructured goto to label_101ce2bcc");
              }
              v64 = *v70;
              if (!CARRY8(v64,v76) && (!CARRY8(v64,v77))) {
                v8._0_16_ = __RNvMs1_NtCs3D23YHuNlAj_7deltadb4ropeINtB5_4RopeNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE27checked_char_boundary_rangeCsf6Ugp14WWaS_9delta_app(v63,v64 + v76,v64 + v77,0x1095efd48);
                v49 = SUB168(v8._0_16_,0);
                v15._0_8_ = v49;
                if !v45 && v44 {
                  __RNvNtCs8Mbv00yxnRz_4core9panicking9panic_fmt(_a_B_tree_cannot_use_both_parent_tracker_kindsinternal_error__entered_unreachable_code__ascend_to_only_finds_internal_nodes_,0x5b,0x1095e9328);
                  __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x17b0);
                }
                v118._8_4_ = 0;
                v118._0_8_ = v63;
                v14._8_8_ = v53;
                v14._0_8_ = v1;
                __RINvMsp_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB6_11BTreeCursorNtNtCs3D23YHuNlAj_7deltadb5chunk9RopeChunkjNtNtB8_9allocator12ArcAllocatorE12seek_forwardjECsf6Ugp14WWaS_9delta_app(v14,v15,1);
                memcpy(v13,v14,0x1a0);
                v115 = v49;
                v116 = SUB168(v8._0_16_,8);
                v117 = v49;
                loop {
                  v8._0_16_ = __RNvXsc_NtCs3D23YHuNlAj_7deltadb4ropeINtB5_15RopeSliceChunksNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorENtNtNtNtCs8Mbv00yxnRz_4core4iter6traits8iterator8Iterator4nextCsf6Ugp14WWaS_9delta_app(v13);
                  if SUB168(v8._0_16_,0) == 0 {
                    break;
                  }
                  v14[0] = 2;
                  v14._8_8_ = SUB168(v8._0_16_,0);
                  v118._0_8_ = SUB168(v8._0_16_,8);
                  v47 = __RNvXs1_NtNtNtCs8Mbv00yxnRz_4core3ops8function5implsQNCINvMs7_NtCs3D23YHuNlAj_7deltadb13worktree_textINtBX_14InsertionStoreNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE18visit_range_chunksNCNvBT_20append_range_to_rope0E0INtB7_5FnMutTNtBX_22ResolvedInsertionRangeEE8call_mutCsf6Ugp14WWaS_9delta_app(&mut v20,v14) as *mut i64;
                  if v47 != core::ptr::null_mut__ {
                    __RNvXNtNtNtCshxvaOLs88l5_5alloc11collections5btree3mapINtB2_8BTreeMapNtNtCs3D23YHuNlAj_7deltadb5delta7DeltaIdNtNtB4_7set_val9SetValZSTENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCsf6Ugp14WWaS_9delta_app(v23);
                    /* kuna: unstructured goto to label_101ce3530 */ panic!("kuna: unstructured goto to label_101ce3530");
                  }
                }
                v74 = 2;
                /* kuna: unstructured goto to label_101ce2bcc */ panic!("kuna: unstructured goto to label_101ce2bcc");
              }
            }
          }
          else {
// label_101ce2d0c:
            if v56 != 0 {
              v60 = 0x10;
              if v105 == b'\0' {
                v60 = 0x14;
              }
              v65 = v56;
              v50 = v57;
              loop {
                v4 = *((v65 + 0x21a) as *mut u16);
                v75 = (v65 + 9) as *mut ();
                v73 = (v4 as u64) << 5;
                v68 = 0xffffffffffffffff;
                v70 = (v65 + 0x150) as *mut u64;
                loop {
                  v48 = v70;
                  v66 = v4 as u64;
                  if v73 == 0 {
                    /* kuna: unstructured goto to label_101ce2dc8 */ panic!("kuna: unstructured goto to label_101ce2dc8");
                  }
                  v66 = *((v75 as i64 + -9) as *mut u64);
                  v52 = v66 < v64;
                  if v64 < v66 {
                    v52 = 0xff;
                  }
                  if (v64 == v66 && (v52 = v9 - *((v75 as i64 + -1) as *mut u8), v52 == b'\0')) {
                    v46 = memcmp(&mut v22,v75,v60);
                    v52 = 0 < v46;
                    if v46 <= -1 {
                      v52 = 0xff;
                    }
                  }
                  v75 = (v75 as i64 + 0x20) as *mut ();
                  v70 = &mut v48[2];
                  v68 += 1;
                  v73 -= 0x20;
                  if !(v52 == 0x1) {
                    break;
                  }
                }
                v66 = v68;
                if v52 == b'\0' {
                  v64 = v48[3];
                  /* kuna: unstructured goto to label_101ce2de8 */ panic!("kuna: unstructured goto to label_101ce2de8");
                }
// label_101ce2dc8:
                if v50 == 0 {
                  /* kuna: unstructured goto to label_101ce2dec */ panic!("kuna: unstructured goto to label_101ce2dec");
                }
                v65 = *((v65 + v66 * 8 + 0x220) as *mut i64);
                v50 -= 1;
              }
            }
          }
// label_101ce2dec:
          v111._8_8_ = v103;
          v111._0_8_ = v102;
          v13._0_16_ = v101._0_16_;
          v49 = __RNvMsi_NtNtNtCshxvaOLs88l5_5alloc11collections5btree3mapINtB5_8BTreeMapNtNtCs3D23YHuNlAj_7deltadb5delta7DeltaIdNtNtB7_7set_val9SetValZSTE6insertCsf6Ugp14WWaS_9delta_app(v23,v13);
          if v49 as i32 != 0 { // branch-flip
            v47 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error3msgReECsf6Ugp14WWaS_9delta_app(_merge_insertion_recipe_contains_a_cycleselected_insertion_backing_is_missingselected_backing_range_is_reversedmerge_insertion_recipe_does_not_cover_its_fragment_rangemerge_insertion_recipe_length_overflowed________base_n________incoming_n_nselected_marker_range_splits_a_UTF_8_charactermerge_insertion_dependency_range_overflowedmerge_insertion_blob_range_overflowedmerge_insertion_inline_range_is_missingmerge_insertion_inline_range_overflowedselected_merge_inline_range_is_not_valid_UTF_8merge_insertion_range_overflowed_,0x27) as *mut i64;
// label_101ce34e8:
            __RNvXNtNtNtCshxvaOLs88l5_5alloc11collections5btree3mapINtB2_8BTreeMapNtNtCs3D23YHuNlAj_7deltadb5delta7DeltaIdNtNtB4_7set_val9SetValZSTENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCsf6Ugp14WWaS_9delta_app(v23);
          }
          else {
            v118._8_8_ = v103;
            v118._0_8_ = v102;
            v14._0_16_ = v101._0_16_;
            v112._8_8_ = 0;
            v112._0_8_ = v59 + 0x10;
            v110._0_1_ = 2;
            v50 = __RINvMso_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB6_5BTreeNtNtCs3D23YHuNlAj_7deltadb13worktree_text19MergeInsertionEntryNtNtB8_9allocator12ArcAllocatorE12find_iterateKb1_NCINvB2_3getINtNtCs8Mbv00yxnRz_4core6option6OptionNtNtB11_5delta7DeltaIdEE0EB11_(v49,v13,v14);
            v65 = v92;
            if ((v50 != 0 && (*((v50 + 0x18) as *mut u64) == v94)) && (*((v50 + 0x20) as *mut u8) == v95)) {
              if *((v50 + 0x20) as *mut u8) != b'\0' { // branch-flip
                if *((v50 + 0x29) as *mut u64) != v98 || *((v50 + 0x21) as *mut i64) != CONCAT17(v97,v96) {
                  /* kuna: unstructured goto to label_101ce3448 */ panic!("kuna: unstructured goto to label_101ce3448");
                }
              }
              else {
                v64 = (*((v50 + 0x21) as *mut u64) & 0xff00ff00ff00ff00) >> 8 | (*((v50 + 0x21) as *mut u64) & 0xff00ff00ff00ff) << 8;
                v64 = (v64 & 0xffff0000ffff0000) >> 0x10 | (v64 & 0xffff0000ffff) << 0x10;
                v60 = v64 >> 0x20 | v64 << 0x20;
                v64 = (CONCAT17(v97,v96) & 0xff00ff00ff00ff00) >> 8 | (v96 as u64 & 0xff00ff00ff00ff) << 8;
                v64 = (v64 & 0xffff0000ffff0000) >> 0x10 | (v64 & 0xffff0000ffff) << 0x10;
                v64 = v64 >> 0x20 | v64 << 0x20;
                if v60 != v64 { // branch-flip
// label_101ce2ed4:
                  v46 = 1;
                  if v60 < v64 {
                    v46 = -1;
                  }
                }
                else {
                  v64 = (*((v50 + 0x29) as *mut u64) & 0xff00ff00ff00ff00) >> 8 | (*((v50 + 0x29) as *mut u64) & 0xff00ff00ff00ff) << 8;
                  v64 = (v64 & 0xffff0000ffff0000) >> 0x10 | (v64 & 0xffff0000ffff) << 0x10;
                  v60 = v64 >> 0x20 | v64 << 0x20;
                  v64 = (v98 & 0xff00ff00ff00ff00) >> 8 | (v98 & 0xff00ff00ff00ff) << 8;
                  v64 = (v64 & 0xffff0000ffff0000) >> 0x10 | (v64 & 0xffff0000ffff) << 0x10;
                  v64 = v64 >> 0x20 | v64 << 0x20;
                  if v60 != v64 {
                    /* kuna: unstructured goto to label_101ce2ed4 */ panic!("kuna: unstructured goto to label_101ce2ed4");
                  }
                  v3 = (*((v50 + 0x31) as *mut u32) & 0xff00ff00) >> 8 | (*((v50 + 0x31) as *mut u32) & 0xff00ff) << 8;
                  v60 = (v3 >> 0x10 | v3 << 0x10) as u64;
                  v3 = (v99 & 0xff00ff00) >> 8 | (v99 & 0xff00ff) << 8;
                  v64 = (v3 >> 0x10 | v3 << 0x10) as u64;
                  if v60 != v64 {
                    /* kuna: unstructured goto to label_101ce2ed4 */ panic!("kuna: unstructured goto to label_101ce2ed4");
                  }
                  v46 = 0;
                }
                if v46 != 0 {
                  /* kuna: unstructured goto to label_101ce3448 */ panic!("kuna: unstructured goto to label_101ce3448");
                }
              }
              v73 = *((v50 + 8) as *mut i64);
              v2 = *((v50 + 0x10) as *mut i64);
              if v92 == v24 {
                __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map12HashMapEntryNtNtCs3D23YHuNlAj_7deltadb5delta7DeltaIdNtNtBR_5btree11BTreeNodeIdEE8grow_oneB1U_(&mut v24);
              }
              v47 = (v91 + v65 * 0x30) as *mut i64;
              *v47 = v50;
              v47[1] = v73;
              v47[2] = v73 + v2 * 0x38;
              v47[3] = 0;
              v47[4] = v76;
              v47[5] = v77;
              v92 = v65 + 1;
              /* kuna: unstructured goto to label_101ce2bdc */ panic!("kuna: unstructured goto to label_101ce2bdc");
            }
// label_101ce3448:
            __RNvMs2_NtCs82bWklYMk3w_3std9backtraceNtB5_9Backtrace7capture(v13);
            v51 = _selected_insertion_backing_is_missingselected_backing_range_is_reversedmerge_insertion_recipe_does_not_cover_its_fragment_rangemerge_insertion_recipe_length_overflowed________base_n________incoming_n_nselected_marker_range_splits_a_UTF_8_charactermerge_insertion_dependency_range_overflowedmerge_insertion_blob_range_overflowedmerge_insertion_inline_range_is_missingmerge_insertion_inline_range_overflowedselected_merge_inline_range_is_not_valid_UTF_8merge_insertion_range_overflowed_;
// label_101ce345c:
            v47 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error9constructINtNtB5_7wrapper12DisplayErrorReEECsf6Ugp14WWaS_9delta_app(v51,0x25,v13) as *mut i64;
            __RNvXNtNtNtCshxvaOLs88l5_5alloc11collections5btree3mapINtB2_8BTreeMapNtNtCs3D23YHuNlAj_7deltadb5delta7DeltaIdNtNtB4_7set_val9SetValZSTENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCsf6Ugp14WWaS_9delta_app(v23);
          }
          /* kuna: unstructured goto to label_101ce3530 */ panic!("kuna: unstructured goto to label_101ce3530");
        }
// label_101ce2bdc:
        if v92 == 0 {
          v47 = core::ptr::null_mut__;
          __RNvXNtNtNtCshxvaOLs88l5_5alloc11collections5btree3mapINtB2_8BTreeMapNtNtCs3D23YHuNlAj_7deltadb5delta7DeltaIdNtNtB4_7set_val9SetValZSTENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCsf6Ugp14WWaS_9delta_app(v23);
          /* kuna: unstructured goto to label_101ce3530 */ panic!("kuna: unstructured goto to label_101ce3530");
        }
        v65 = v91 + v92 * 0x30;
        v64 = *((v65 + -0x10) as *mut u64);
        v60 = *((v65 + -8) as *mut u64);
        if (v64 >= v60 || (v68 = *((v65 + -0x18) as *mut u64), v68 >= v60)) {
          __RINvMsi_NtNtNtCshxvaOLs88l5_5alloc11collections5btree3mapINtB6_8BTreeMapNtNtCs3D23YHuNlAj_7deltadb5delta7DeltaIdNtNtB8_7set_val9SetValZSTE6removeB18_ECsf6Ugp14WWaS_9delta_app(v23,*((v65 + -0x30) as *mut i64) + 0x18);
          v74 = 2;
          if v92 != 0 {
            v92 -= 1;
          }
          /* kuna: unstructured goto to label_101ce2bcc */ panic!("kuna: unstructured goto to label_101ce2bcc");
        }
        v48 = *((v65 + -0x28) as *mut *mut u64);
        if v48 == *((v65 + -0x20) as *mut *mut u64) {
          __RNvMs2_NtCs82bWklYMk3w_3std9backtraceNtB5_9Backtrace7capture(v13);
          v47 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error9constructINtNtB5_7wrapper12DisplayErrorReEECsf6Ugp14WWaS_9delta_app(_merge_insertion_recipe_does_not_cover_its_fragment_rangemerge_insertion_recipe_length_overflowed________base_n________incoming_n_nselected_marker_range_splits_a_UTF_8_charactermerge_insertion_dependency_range_overflowedmerge_insertion_blob_range_overflowedmerge_insertion_inline_range_is_missingmerge_insertion_inline_range_overflowedselected_merge_inline_range_is_not_valid_UTF_8merge_insertion_range_overflowed_,0x38,v13) as *mut i64;
          __RNvXNtNtNtCshxvaOLs88l5_5alloc11collections5btree3mapINtB2_8BTreeMapNtNtCs3D23YHuNlAj_7deltadb5delta7DeltaIdNtNtB4_7set_val9SetValZSTENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCsf6Ugp14WWaS_9delta_app(v23);
          /* kuna: unstructured goto to label_101ce3530 */ panic!("kuna: unstructured goto to label_101ce3530");
        }
        *((v65 + -0x28) as *mut *mut u64) = &mut v48[7];
        v74 = *(&mut v48[6] as *mut u8) - 2;
        if *(&mut v48[6] as *mut u8) <= 1 {
          v74 = 1;
        }
        if 2 <= v74 { // branch-flip
          v70 = &mut v48[1];
        }
        else {
          v70 = v48;
          if v74 == 0 {
            v70 = (*(v48 as *mut u8) as u64 * 8 + 0x107dd62e8) as *mut u64;
          }
        }
        v66 = *v70 + v68;
        if CARRY8(*v70,v68) {
          __RNvMs2_NtCs82bWklYMk3w_3std9backtraceNtB5_9Backtrace7capture(v13);
          v47 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error9constructINtNtB5_7wrapper12DisplayErrorReEECsf6Ugp14WWaS_9delta_app(_merge_insertion_recipe_length_overflowed________base_n________incoming_n_nselected_marker_range_splits_a_UTF_8_charactermerge_insertion_dependency_range_overflowedmerge_insertion_blob_range_overflowedmerge_insertion_inline_range_is_missingmerge_insertion_inline_range_overflowedselected_merge_inline_range_is_not_valid_UTF_8merge_insertion_range_overflowed_,0x28,v13) as *mut i64;
          __RNvXNtNtNtCshxvaOLs88l5_5alloc11collections5btree3mapINtB2_8BTreeMapNtNtCs3D23YHuNlAj_7deltadb5delta7DeltaIdNtNtB4_7set_val9SetValZSTENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCsf6Ugp14WWaS_9delta_app(v23);
          /* kuna: unstructured goto to label_101ce3530 */ panic!("kuna: unstructured goto to label_101ce3530");
        }
        *((v65 + -0x18) as *mut u64) = v66;
        v69 = v68;
        if v68 <= v64 {
          v69 = v64;
        }
        if v60 <= v66 {
          v66 = v60;
        }
        v74 = 2;
        v60 = v66 - v69;
        if !(v69 <= v66 && v60 != 0) {
          /* kuna: unstructured goto to label_101ce2bcc */ panic!("kuna: unstructured goto to label_101ce2bcc");
        }
        v69 -= v68;
        v74 = *(&mut v48[6] as *mut u8);
        v5 = v74 - 2;
        if v74 <= 1 {
          v5 = 1;
        }
        if v5 <= 1 {
          if v5 == 0 {
            v71 = *((*(v48 as *mut u8) as u64 * 8 + 0x107dd62e8) as *mut u64);
            v66 -= v68;
            if (v69 <= v66 && v66 <= v71 && ((v65 = *((*(v48 as *mut u8) as u64 * 8 + 0x1095f0680) as *mut i64), v69 == v71 || (((v64 <= v68 || (0xc0 <= *((v65 + v69) as *mut u8))) && ((v66 == v71 || (0xc0 <= *((v65 + v66) as *mut u8))))))))) {
              v13[0] = 2;
              v110 = v65 + v69;
              v111._0_8_ = v60;
              v47 = __RNvXs1_NtNtNtCs8Mbv00yxnRz_4core3ops8function5implsQNCINvMs7_NtCs3D23YHuNlAj_7deltadb13worktree_textINtBX_14InsertionStoreNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE18visit_range_chunksNCNvBT_20append_range_to_rope0E0INtB7_5FnMutTNtBX_22ResolvedInsertionRangeEE8call_mutCsf6Ugp14WWaS_9delta_app(&mut v20,v13) as *mut i64;
              /* kuna: unstructured goto to label_101ce2c18 */ panic!("kuna: unstructured goto to label_101ce2c18");
            }
            __RNvMs2_NtCs82bWklYMk3w_3std9backtraceNtB5_9Backtrace7capture(v13);
            v47 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error9constructINtNtB5_7wrapper12DisplayErrorReEECsf6Ugp14WWaS_9delta_app(_selected_marker_range_splits_a_UTF_8_charactermerge_insertion_dependency_range_overflowedmerge_insertion_blob_range_overflowedmerge_insertion_inline_range_is_missingmerge_insertion_inline_range_overflowedselected_merge_inline_range_is_not_valid_UTF_8merge_insertion_range_overflowed_,0x2e,v13) as *mut i64;
            __RNvXNtNtNtCshxvaOLs88l5_5alloc11collections5btree3mapINtB2_8BTreeMapNtNtCs3D23YHuNlAj_7deltadb5delta7DeltaIdNtNtB4_7set_val9SetValZSTENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCsf6Ugp14WWaS_9delta_app(v23);
            /* kuna: unstructured goto to label_101ce3530 */ panic!("kuna: unstructured goto to label_101ce3530");
          }
          v76 = v48[1] + v69;
          if (CARRY8(v48[1],v69) || (v77 = v76 + v60, CARRY8(v76,v60))) {
            __RNvMs2_NtCs82bWklYMk3w_3std9backtraceNtB5_9Backtrace7capture(v13);
            v47 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error9constructINtNtB5_7wrapper12DisplayErrorReEECsf6Ugp14WWaS_9delta_app(_merge_insertion_dependency_range_overflowedmerge_insertion_blob_range_overflowedmerge_insertion_inline_range_is_missingmerge_insertion_inline_range_overflowedselected_merge_inline_range_is_not_valid_UTF_8merge_insertion_range_overflowed_,0x2b,v13) as *mut i64;
            __RNvXNtNtNtCshxvaOLs88l5_5alloc11collections5btree3mapINtB2_8BTreeMapNtNtCs3D23YHuNlAj_7deltadb5delta7DeltaIdNtNtB4_7set_val9SetValZSTENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCsf6Ugp14WWaS_9delta_app(v23);
            /* kuna: unstructured goto to label_101ce3530 */ panic!("kuna: unstructured goto to label_101ce3530");
          }
          v101._0_16_ = *(&mut v48[2] as *mut [u8; 16]);
          v102 = v48[4];
          v103 = v48[5];
          /* kuna: unstructured goto to label_101ce2bcc */ panic!("kuna: unstructured goto to label_101ce2bcc");
        }
        if v5 != 2 {
          v64 = *v48 + v69;
          if (CARRY8(*v48,v69) || (CARRY8(v64,v60))) {
            __RNvMs2_NtCs82bWklYMk3w_3std9backtraceNtB5_9Backtrace7capture(v13);
            v51 = _merge_insertion_inline_range_overflowedselected_merge_inline_range_is_not_valid_UTF_8merge_insertion_range_overflowed_;
          }
          else {
            v50 = *((*((v65 + -0x30) as *mut i64) + 0x40) as *mut i64);
            if v50 != 0 && v64 + v60 <= *((*((v65 + -0x30) as *mut i64) + 0x48) as *mut u64) {
              __RNvNtNtCs8Mbv00yxnRz_4core3str8converts9from_utf8(v13,v50 + v64);
              if v13._0_8_ != 1 {
                v64 = v110;
                v13[0] = 2;
                v13._0_16_ = CONCAT88(v64,v13._0_8_);
                v47 = __RNvXs1_NtNtNtCs8Mbv00yxnRz_4core3ops8function5implsQNCINvMs7_NtCs3D23YHuNlAj_7deltadb13worktree_textINtBX_14InsertionStoreNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE18visit_range_chunksNCNvBT_20append_range_to_rope0E0INtB7_5FnMutTNtBX_22ResolvedInsertionRangeEE8call_mutCsf6Ugp14WWaS_9delta_app(&mut v20,v13) as *mut i64;
                /* kuna: unstructured goto to label_101ce3384 */ panic!("kuna: unstructured goto to label_101ce3384");
              }
              v47 = __RINvXNtNtCs6SvTSpOxgPN_6anyhow7context3extNtNtNtCs8Mbv00yxnRz_4core3str5error9Utf8ErrorNtB3_8StdError11ext_contextReECsf6Ugp14WWaS_9delta_app(&mut v13[8],_selected_merge_inline_range_is_not_valid_UTF_8merge_insertion_range_overflowed_,0x2e) as *mut i64;
              __RNvXNtNtNtCshxvaOLs88l5_5alloc11collections5btree3mapINtB2_8BTreeMapNtNtCs3D23YHuNlAj_7deltadb5delta7DeltaIdNtNtB4_7set_val9SetValZSTENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCsf6Ugp14WWaS_9delta_app(v23);
              /* kuna: unstructured goto to label_101ce3530 */ panic!("kuna: unstructured goto to label_101ce3530");
            }
            __RNvMs2_NtCs82bWklYMk3w_3std9backtraceNtB5_9Backtrace7capture(v13);
            v51 = _merge_insertion_inline_range_is_missingmerge_insertion_inline_range_overflowedselected_merge_inline_range_is_not_valid_UTF_8merge_insertion_range_overflowed_;
          }
          v47 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error9constructINtNtB5_7wrapper12DisplayErrorReEECsf6Ugp14WWaS_9delta_app(v51,0x27,v13) as *mut i64;
          /* kuna: unstructured goto to label_101ce33f0 */ panic!("kuna: unstructured goto to label_101ce33f0");
        }
        v64 = *v48;
        if CARRY8(v64,v69) {
          __RNvMs2_NtCs82bWklYMk3w_3std9backtraceNtB5_9Backtrace7capture(v13);
          v51 = _merge_insertion_blob_range_overflowedmerge_insertion_inline_range_is_missingmerge_insertion_inline_range_overflowedselected_merge_inline_range_is_not_valid_UTF_8merge_insertion_range_overflowed_;
          /* kuna: unstructured goto to label_101ce345c */ panic!("kuna: unstructured goto to label_101ce345c");
        }
        *((v13 as u64 | 1) as *mut [u8; 16]) = *(&mut v48[2] as *mut [u8; 16]);
        *(((v13 as u64 | 1) as *mut [u8; 16])[1] as *mut u32) = *(&mut v48[4] as *mut u32);
        v13[0] = 1;
        v111._8_8_ = v64 + v69;
        v112._0_8_ = v60;
        v47 = __RNvXs1_NtNtNtCs8Mbv00yxnRz_4core3ops8function5implsQNCINvMs7_NtCs3D23YHuNlAj_7deltadb13worktree_textINtBX_14InsertionStoreNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE18visit_range_chunksNCNvBT_20append_range_to_rope0E0INtB7_5FnMutTNtBX_22ResolvedInsertionRangeEE8call_mutCsf6Ugp14WWaS_9delta_app(&mut v20,v13) as *mut i64;
// label_101ce3384:
        v74 = 2;
        if v47 == core::ptr::null_mut__ {
          /* kuna: unstructured goto to label_101ce2bcc */ panic!("kuna: unstructured goto to label_101ce2bcc");
        }
// label_101ce33f0:
        __RNvXNtNtNtCshxvaOLs88l5_5alloc11collections5btree3mapINtB2_8BTreeMapNtNtCs3D23YHuNlAj_7deltadb5delta7DeltaIdNtNtB4_7set_val9SetValZSTENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCsf6Ugp14WWaS_9delta_app(v23);
// label_101ce3530:
        if v24 != 0 {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v91,v24 * 0x30,8);
        }
        if v47 != core::ptr::null_mut__ {
          /* kuna: unstructured goto to label_101ce341c */ panic!("kuna: unstructured goto to label_101ce341c");
        }
      }
      v67 = &mut v67[7];
      if v67 == v54 {
        break;
      }
    }
  }
  if v10 != 0 {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v11,v10 * 0x38,8);
  }
  v47 = v26;
  v62 = v16;
  v83 = v85;
  if v16 != core::ptr::null_mut__ {
    a0[0x27] = v85;
    a0[0x25] = v27 as u64;
    a0[0x26] = v84;
    memcpy(a0,&mut v12,0x118);
    a0[0x23] = v62 as u64;
    a0[0x24] = v47 as u64;
    return;
  }
// label_101ce37b0:
  *a0 = 0;
  a0[1] = v47 as u64;
  v53 = *v12;
  *v12 = v53 + -1;
  LORelease();
  if v53 == 1 {
    DataMemoryBarrier(2,1);
    __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtCs2EvyNBZUBuT_17delta_collections5btree9BTreeNodeINtNtCs3D23YHuNlAj_7deltadb14fragment_index8FragmentNtNtB1D_5delta7DeltaIdENtNtBL_9allocator12ArcAllocatorEE9drop_slowB1D_(&mut v12);
  }
  if v28 != core::ptr::null_mut__ {
    v53 = *v28;
    *v28 = v53 + -1;
    LORelease();
    if v53 == 1 {
      DataMemoryBarrier(2,1);
      __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map14CowHashMapNodeNtNtBL_5btree11BTreeNodeIdB1M_NtNtBL_9allocator12ArcAllocatorEE9drop_slowCs3D23YHuNlAj_7deltadb(&mut v28);
    }
    v53 = *v29[0];
    *v29[0] = v53 + -1;
    LORelease();
    if v53 == 1 {
      DataMemoryBarrier(2,1);
      __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map14CowHashMapNodeINtNtCs3D23YHuNlAj_7deltadb14fragment_index10FragmentIdNtNtB1R_5delta7DeltaIdENtNtBL_5btree11BTreeNodeIdNtNtBL_9allocator12ArcAllocatorEE9drop_slowB1R_(v29);
    }
  }
  if v78 != 0 {
    __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtCs2EvyNBZUBuT_17delta_collections13cow_btree_map11CowBTreeMapNtNtBG_5btree11BTreeNodeIdB1F_NtNtBG_9allocator12ArcAllocatorEECsf6Ugp14WWaS_9delta_app(v78);
    v47 = *(((v78 + 0x28) as *mut u64) as *mut *mut i64);
    v53 = *v47;
    *v47 = v53 + -1;
    LORelease();
    if v53 == 1 {
      DataMemoryBarrier(2,1);
      __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtCs2EvyNBZUBuT_17delta_collections5btree9BTreeNodeINtNtBL_13cow_btree_map16CowBTreeMapEntryINtNtCs3D23YHuNlAj_7deltadb14fragment_index10FragmentIdNtNtB2i_5delta7DeltaIdENtBJ_11BTreeNodeIdENtNtBL_9allocator12ArcAllocatorEE9drop_slowB2i_((v78 + 0x28) as *mut u64);
    }
    v47 = *(((v78 + 0x30) as *mut u64) as *mut *mut i64);
    if v47 != core::ptr::null_mut__ {
      v53 = *v47;
      *v47 = v53 + -1;
      LORelease();
      if v53 == 1 {
        DataMemoryBarrier(2,1);
        __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map14CowHashMapNodeNtNtBL_5btree11BTreeNodeIdB1M_NtNtBL_9allocator12ArcAllocatorEE9drop_slowCs3D23YHuNlAj_7deltadb((v78 + 0x30) as *mut u64);
      }
      v47 = *(((v78 + 0x38) as *mut u64) as *mut *mut i64);
      v53 = *v47;
      *v47 = v53 + -1;
      LORelease();
      if v53 == 1 {
        DataMemoryBarrier(2,1);
        __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map14CowHashMapNodeuNtNtBL_5btree11BTreeNodeIdNtNtBL_9allocator12ArcAllocatorEE9drop_slowCs3D23YHuNlAj_7deltadb((v78 + 0x38) as *mut u64);
      }
    }
    v53 = *((v78 + 0x48) as *mut i64);
    if v53 != 0 {
      __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtCs2EvyNBZUBuT_17delta_collections13cow_btree_map11CowBTreeMapNtNtBG_5btree11BTreeNodeIdB1F_NtNtBG_9allocator12ArcAllocatorEECsf6Ugp14WWaS_9delta_app(v53);
      v47 = *(((v53 + 0x28) as *mut u64) as *mut *mut i64);
      v63 = *v47;
      *v47 = v63 + -1;
      LORelease();
      if v63 == 1 {
        DataMemoryBarrier(2,1);
        __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtCs2EvyNBZUBuT_17delta_collections5btree9BTreeNodeINtNtBL_13cow_btree_map16CowBTreeMapEntryuNtBJ_11BTreeNodeIdENtNtBL_9allocator12ArcAllocatorEE9drop_slowCs3D23YHuNlAj_7deltadb((v53 + 0x28) as *mut u64);
      }
      v47 = *(((v53 + 0x30) as *mut u64) as *mut *mut i64);
      if v47 != core::ptr::null_mut__ {
        v63 = *v47;
        *v47 = v63 + -1;
        LORelease();
        if v63 == 1 {
          DataMemoryBarrier(2,1);
          __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map14CowHashMapNodeNtNtBL_5btree11BTreeNodeIdB1M_NtNtBL_9allocator12ArcAllocatorEE9drop_slowCs3D23YHuNlAj_7deltadb((v53 + 0x30) as *mut u64);
        }
        v47 = *(((v53 + 0x38) as *mut u64) as *mut *mut i64);
        v63 = *v47;
        *v47 = v63 + -1;
        LORelease();
        if v63 == 1 {
          DataMemoryBarrier(2,1);
          __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map14CowHashMapNodeuNtNtBL_5btree11BTreeNodeIdNtNtBL_9allocator12ArcAllocatorEE9drop_slowCs3D23YHuNlAj_7deltadb((v53 + 0x38) as *mut u64);
        }
      }
      v63 = *((v53 + 0x48) as *mut i64);
      if v63 != 0 {
        __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtCs2EvyNBZUBuT_17delta_collections5btree20OrderedParentTrackerINtNtBG_13cow_btree_map16CowBTreeMapEntryuNtBE_11BTreeNodeIdENtNtBG_9allocator12ArcAllocatorEECsf6Ugp14WWaS_9delta_app(v63);
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v63,0x58,8);
      }
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v53,0x58,8);
    }
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v78,0x58,8);
  }
  v53 = *v30;
  *v30 = v53 + -1;
  LORelease();
  if v53 == 1 {
    DataMemoryBarrier(2,1);
    __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtCs2EvyNBZUBuT_17delta_collections5btree9BTreeNodeINtNtBL_13cow_btree_map16CowBTreeMapEntryINtNtCs3D23YHuNlAj_7deltadb4text11InsertionIdNtNtB2i_5delta7DeltaIdENtBJ_11BTreeNodeIdENtNtBL_9allocator12ArcAllocatorEE9drop_slowB2i_(&mut v30);
  }
  if v31 != core::ptr::null_mut__ {
    v53 = *v31;
    *v31 = v53 + -1;
    LORelease();
    if v53 == 1 {
      DataMemoryBarrier(2,1);
      __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map14CowHashMapNodeNtNtBL_5btree11BTreeNodeIdB1M_NtNtBL_9allocator12ArcAllocatorEE9drop_slowCs3D23YHuNlAj_7deltadb(&mut v31);
    }
    v53 = *v32[0];
    *v32[0] = v53 + -1;
    LORelease();
    if v53 == 1 {
      DataMemoryBarrier(2,1);
      __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map14CowHashMapNodeuNtNtBL_5btree11BTreeNodeIdNtNtBL_9allocator12ArcAllocatorEE9drop_slowCs3D23YHuNlAj_7deltadb(v32);
    }
  }
  if v79 != 0 {
    __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtCs2EvyNBZUBuT_17delta_collections13cow_btree_map11CowBTreeMapNtNtBG_5btree11BTreeNodeIdB1F_NtNtBG_9allocator12ArcAllocatorEECsf6Ugp14WWaS_9delta_app(v79);
    v47 = *(((v79 + 0x28) as *mut u64) as *mut *mut i64);
    v53 = *v47;
    *v47 = v53 + -1;
    LORelease();
    if v53 == 1 {
      DataMemoryBarrier(2,1);
      __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtCs2EvyNBZUBuT_17delta_collections5btree9BTreeNodeINtNtBL_13cow_btree_map16CowBTreeMapEntryuNtBJ_11BTreeNodeIdENtNtBL_9allocator12ArcAllocatorEE9drop_slowCs3D23YHuNlAj_7deltadb((v79 + 0x28) as *mut u64);
    }
    v47 = *(((v79 + 0x30) as *mut u64) as *mut *mut i64);
    if v47 != core::ptr::null_mut__ {
      v53 = *v47;
      *v47 = v53 + -1;
      LORelease();
      if v53 == 1 {
        DataMemoryBarrier(2,1);
        __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map14CowHashMapNodeNtNtBL_5btree11BTreeNodeIdB1M_NtNtBL_9allocator12ArcAllocatorEE9drop_slowCs3D23YHuNlAj_7deltadb((v79 + 0x30) as *mut u64);
      }
      v47 = *(((v79 + 0x38) as *mut u64) as *mut *mut i64);
      v53 = *v47;
      *v47 = v53 + -1;
      LORelease();
      if v53 == 1 {
        DataMemoryBarrier(2,1);
        __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map14CowHashMapNodeuNtNtBL_5btree11BTreeNodeIdNtNtBL_9allocator12ArcAllocatorEE9drop_slowCs3D23YHuNlAj_7deltadb((v79 + 0x38) as *mut u64);
      }
    }
    v53 = *((v79 + 0x48) as *mut i64);
    if v53 != 0 {
      __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtCs2EvyNBZUBuT_17delta_collections5btree20OrderedParentTrackerINtNtBG_13cow_btree_map16CowBTreeMapEntryuNtBE_11BTreeNodeIdENtNtBG_9allocator12ArcAllocatorEECsf6Ugp14WWaS_9delta_app(v53);
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v53,0x58,8);
    }
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v79,0x58,8);
  }
  v53 = *v33;
  *v33 = v53 + -1;
  LORelease();
  if v53 == 1 {
    DataMemoryBarrier(2,1);
    __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtCs2EvyNBZUBuT_17delta_collections5btree9BTreeNodeINtNtCs3D23YHuNlAj_7deltadb14fragment_index13FragmentAliasNtNtB1D_5delta7DeltaIdENtNtBL_9allocator12ArcAllocatorEE9drop_slowB1D_(&mut v33);
  }
  if v34 != core::ptr::null_mut__ {
    v53 = *v34;
    *v34 = v53 + -1;
    LORelease();
    if v53 == 1 {
      DataMemoryBarrier(2,1);
      __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map14CowHashMapNodeNtNtBL_5btree11BTreeNodeIdB1M_NtNtBL_9allocator12ArcAllocatorEE9drop_slowCs3D23YHuNlAj_7deltadb(&mut v34);
    }
    v53 = *v35[0];
    *v35[0] = v53 + -1;
    LORelease();
    if v53 == 1 {
      DataMemoryBarrier(2,1);
      __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map14CowHashMapNodeuNtNtBL_5btree11BTreeNodeIdNtNtBL_9allocator12ArcAllocatorEE9drop_slowCs3D23YHuNlAj_7deltadb(v35);
    }
  }
  if v80 != 0 {
    __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtCs2EvyNBZUBuT_17delta_collections13cow_btree_map11CowBTreeMapNtNtBG_5btree11BTreeNodeIdB1F_NtNtBG_9allocator12ArcAllocatorEECsf6Ugp14WWaS_9delta_app(v80);
    v47 = *(((v80 + 0x28) as *mut u64) as *mut *mut i64);
    v53 = *v47;
    *v47 = v53 + -1;
    LORelease();
    if v53 == 1 {
      DataMemoryBarrier(2,1);
      __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtCs2EvyNBZUBuT_17delta_collections5btree9BTreeNodeINtNtBL_13cow_btree_map16CowBTreeMapEntryuNtBJ_11BTreeNodeIdENtNtBL_9allocator12ArcAllocatorEE9drop_slowCs3D23YHuNlAj_7deltadb((v80 + 0x28) as *mut u64);
    }
    v47 = *(((v80 + 0x30) as *mut u64) as *mut *mut i64);
    if v47 != core::ptr::null_mut__ {
      v53 = *v47;
      *v47 = v53 + -1;
      LORelease();
      if v53 == 1 {
        DataMemoryBarrier(2,1);
        __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map14CowHashMapNodeNtNtBL_5btree11BTreeNodeIdB1M_NtNtBL_9allocator12ArcAllocatorEE9drop_slowCs3D23YHuNlAj_7deltadb((v80 + 0x30) as *mut u64);
      }
      v47 = *(((v80 + 0x38) as *mut u64) as *mut *mut i64);
      v53 = *v47;
      *v47 = v53 + -1;
      LORelease();
      if v53 == 1 {
        DataMemoryBarrier(2,1);
        __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map14CowHashMapNodeuNtNtBL_5btree11BTreeNodeIdNtNtBL_9allocator12ArcAllocatorEE9drop_slowCs3D23YHuNlAj_7deltadb((v80 + 0x38) as *mut u64);
      }
    }
    v53 = *((v80 + 0x48) as *mut i64);
    if v53 != 0 {
      __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtCs2EvyNBZUBuT_17delta_collections5btree20OrderedParentTrackerINtNtBG_13cow_btree_map16CowBTreeMapEntryuNtBE_11BTreeNodeIdENtNtBG_9allocator12ArcAllocatorEECsf6Ugp14WWaS_9delta_app(v53);
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v53,0x58,8);
    }
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v80,0x58,8);
  }
  __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtCs2EvyNBZUBuT_17delta_collections5btree5BTreeINtNtCs3D23YHuNlAj_7deltadb4seal21IndexedSealedIntervalNtNtB1u_5delta7DeltaIdENtNtBG_9allocator12ArcAllocatorEECsf6Ugp14WWaS_9delta_app(v36);
  v53 = *v37;
  *v37 = v53 + -1;
  LORelease();
  if v53 == 1 {
    DataMemoryBarrier(2,1);
    __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtCs2EvyNBZUBuT_17delta_collections5btree9BTreeNodeNtNtCs3D23YHuNlAj_7deltadb4seal14ObservedSealIdNtNtBL_9allocator12ArcAllocatorEE9drop_slowB1C_(&mut v37);
  }
  if v38 != core::ptr::null_mut__ {
    v53 = *v38;
    *v38 = v53 + -1;
    LORelease();
    if v53 == 1 {
      DataMemoryBarrier(2,1);
      __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map14CowHashMapNodeNtNtBL_5btree11BTreeNodeIdB1M_NtNtBL_9allocator12ArcAllocatorEE9drop_slowCs3D23YHuNlAj_7deltadb(&mut v38);
    }
    v53 = *v39[0];
    *v39[0] = v53 + -1;
    LORelease();
    if v53 == 1 {
      DataMemoryBarrier(2,1);
      __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map14CowHashMapNodeNtNtCs3D23YHuNlAj_7deltadb5delta7DeltaIdNtNtBL_5btree11BTreeNodeIdNtNtBL_9allocator12ArcAllocatorEE9drop_slowB1Q_(v39);
    }
  }
  if v81 != 0 {
    __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtCs2EvyNBZUBuT_17delta_collections13cow_btree_map11CowBTreeMapNtNtBG_5btree11BTreeNodeIdB1F_NtNtBG_9allocator12ArcAllocatorEECsf6Ugp14WWaS_9delta_app(v81);
    v47 = *(((v81 + 0x28) as *mut u64) as *mut *mut i64);
    v53 = *v47;
    *v47 = v53 + -1;
    LORelease();
    if v53 == 1 {
      DataMemoryBarrier(2,1);
      __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtCs2EvyNBZUBuT_17delta_collections5btree9BTreeNodeINtNtBL_13cow_btree_map16CowBTreeMapEntryNtNtCs3D23YHuNlAj_7deltadb5delta7DeltaIdNtBJ_11BTreeNodeIdENtNtBL_9allocator12ArcAllocatorEE9drop_slowB2h_((v81 + 0x28) as *mut u64);
    }
    v47 = *(((v81 + 0x30) as *mut u64) as *mut *mut i64);
    if v47 != core::ptr::null_mut__ {
      v53 = *v47;
      *v47 = v53 + -1;
      LORelease();
      if v53 == 1 {
        DataMemoryBarrier(2,1);
        __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map14CowHashMapNodeNtNtBL_5btree11BTreeNodeIdB1M_NtNtBL_9allocator12ArcAllocatorEE9drop_slowCs3D23YHuNlAj_7deltadb((v81 + 0x30) as *mut u64);
      }
      v47 = *(((v81 + 0x38) as *mut u64) as *mut *mut i64);
      v53 = *v47;
      *v47 = v53 + -1;
      LORelease();
      if v53 == 1 {
        DataMemoryBarrier(2,1);
        __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map14CowHashMapNodeuNtNtBL_5btree11BTreeNodeIdNtNtBL_9allocator12ArcAllocatorEE9drop_slowCs3D23YHuNlAj_7deltadb((v81 + 0x38) as *mut u64);
      }
    }
    v53 = *((v81 + 0x48) as *mut i64);
    if v53 != 0 {
      __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtCs2EvyNBZUBuT_17delta_collections13cow_btree_map11CowBTreeMapNtNtBG_5btree11BTreeNodeIdB1F_NtNtBG_9allocator12ArcAllocatorEECsf6Ugp14WWaS_9delta_app(v53);
      v47 = *(((v53 + 0x28) as *mut u64) as *mut *mut i64);
      v63 = *v47;
      *v47 = v63 + -1;
      LORelease();
      if v63 == 1 {
        DataMemoryBarrier(2,1);
        __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtCs2EvyNBZUBuT_17delta_collections5btree9BTreeNodeINtNtBL_13cow_btree_map16CowBTreeMapEntryuNtBJ_11BTreeNodeIdENtNtBL_9allocator12ArcAllocatorEE9drop_slowCs3D23YHuNlAj_7deltadb((v53 + 0x28) as *mut u64);
      }
      v47 = *(((v53 + 0x30) as *mut u64) as *mut *mut i64);
      if v47 != core::ptr::null_mut__ {
        v63 = *v47;
        *v47 = v63 + -1;
        LORelease();
        if v63 == 1 {
          DataMemoryBarrier(2,1);
          __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map14CowHashMapNodeNtNtBL_5btree11BTreeNodeIdB1M_NtNtBL_9allocator12ArcAllocatorEE9drop_slowCs3D23YHuNlAj_7deltadb((v53 + 0x30) as *mut u64);
        }
        v47 = *(((v53 + 0x38) as *mut u64) as *mut *mut i64);
        v63 = *v47;
        *v47 = v63 + -1;
        LORelease();
        if v63 == 1 {
          DataMemoryBarrier(2,1);
          __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map14CowHashMapNodeuNtNtBL_5btree11BTreeNodeIdNtNtBL_9allocator12ArcAllocatorEE9drop_slowCs3D23YHuNlAj_7deltadb((v53 + 0x38) as *mut u64);
        }
      }
      v63 = *((v53 + 0x48) as *mut i64);
      if v63 != 0 {
        __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtCs2EvyNBZUBuT_17delta_collections5btree20OrderedParentTrackerINtNtBG_13cow_btree_map16CowBTreeMapEntryuNtBE_11BTreeNodeIdENtNtBG_9allocator12ArcAllocatorEECsf6Ugp14WWaS_9delta_app(v63);
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v63,0x58,8);
      }
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v53,0x58,8);
    }
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v81,0x58,8);
  }
  __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtCs2EvyNBZUBuT_17delta_collections5btree5BTreeINtNtCs3D23YHuNlAj_7deltadb4seal21IndexedSealedIntervalNtNtB1u_5delta7DeltaIdENtNtBG_9allocator12ArcAllocatorEECsf6Ugp14WWaS_9delta_app(v40);
  v53 = *v41;
  *v41 = v53 + -1;
  LORelease();
  if v53 == 1 {
    DataMemoryBarrier(2,1);
    __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtCs2EvyNBZUBuT_17delta_collections5btree9BTreeNodeINtNtBL_13cow_btree_map16CowBTreeMapEntryNtNtCs3D23YHuNlAj_7deltadb5delta7DeltaIdNtBJ_11BTreeNodeIdENtNtBL_9allocator12ArcAllocatorEE9drop_slowB2h_(&mut v41);
  }
  if v42 != core::ptr::null_mut__ {
    v53 = *v42;
    *v42 = v53 + -1;
    LORelease();
    if v53 == 1 {
      DataMemoryBarrier(2,1);
      __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map14CowHashMapNodeNtNtBL_5btree11BTreeNodeIdB1M_NtNtBL_9allocator12ArcAllocatorEE9drop_slowCs3D23YHuNlAj_7deltadb(&mut v42);
    }
    v53 = *v43[0];
    *v43[0] = v53 + -1;
    LORelease();
    if v53 == 1 {
      DataMemoryBarrier(2,1);
      __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map14CowHashMapNodeINtNtCs3D23YHuNlAj_7deltadb4text11InsertionIdNtNtB1R_5delta7DeltaIdENtNtBL_5btree11BTreeNodeIdNtNtBL_9allocator12ArcAllocatorEE9drop_slowB1R_(v43);
    }
  }
  if v82 == 0 {
    return;
  }
  __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtCs2EvyNBZUBuT_17delta_collections13cow_btree_map11CowBTreeMapNtNtBG_5btree11BTreeNodeIdB1F_NtNtBG_9allocator12ArcAllocatorEECsf6Ugp14WWaS_9delta_app(v82);
  v47 = *(((v82 + 0x28) as *mut u64) as *mut *mut i64);
  v53 = *v47;
  *v47 = v53 + -1;
  LORelease();
  if v53 == 1 {
    DataMemoryBarrier(2,1);
    __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtCs2EvyNBZUBuT_17delta_collections5btree9BTreeNodeINtNtBL_13cow_btree_map16CowBTreeMapEntryINtNtCs3D23YHuNlAj_7deltadb4text11InsertionIdNtNtB2i_5delta7DeltaIdENtBJ_11BTreeNodeIdENtNtBL_9allocator12ArcAllocatorEE9drop_slowB2i_((v82 + 0x28) as *mut u64);
  }
  v47 = *(((v82 + 0x30) as *mut u64) as *mut *mut i64);
  if v47 != core::ptr::null_mut__ {
    v53 = *v47;
    *v47 = v53 + -1;
    LORelease();
    if v53 == 1 {
      DataMemoryBarrier(2,1);
      __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map14CowHashMapNodeNtNtBL_5btree11BTreeNodeIdB1M_NtNtBL_9allocator12ArcAllocatorEE9drop_slowCs3D23YHuNlAj_7deltadb((v82 + 0x30) as *mut u64);
    }
    v47 = *(((v82 + 0x38) as *mut u64) as *mut *mut i64);
    v53 = *v47;
    *v47 = v53 + -1;
    LORelease();
    if v53 == 1 {
      DataMemoryBarrier(2,1);
      __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map14CowHashMapNodeuNtNtBL_5btree11BTreeNodeIdNtNtBL_9allocator12ArcAllocatorEE9drop_slowCs3D23YHuNlAj_7deltadb((v82 + 0x38) as *mut u64);
    }
  }
  v53 = *((v82 + 0x48) as *mut i64);
  if v53 != 0 {
    __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtCs2EvyNBZUBuT_17delta_collections13cow_btree_map11CowBTreeMapNtNtBG_5btree11BTreeNodeIdB1F_NtNtBG_9allocator12ArcAllocatorEECsf6Ugp14WWaS_9delta_app(v53);
    v47 = *(((v53 + 0x28) as *mut u64) as *mut *mut i64);
    v63 = *v47;
    *v47 = v63 + -1;
    LORelease();
    if v63 == 1 {
      DataMemoryBarrier(2,1);
      __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtCs2EvyNBZUBuT_17delta_collections5btree9BTreeNodeINtNtBL_13cow_btree_map16CowBTreeMapEntryuNtBJ_11BTreeNodeIdENtNtBL_9allocator12ArcAllocatorEE9drop_slowCs3D23YHuNlAj_7deltadb((v53 + 0x28) as *mut u64);
    }
    v47 = *(((v53 + 0x30) as *mut u64) as *mut *mut i64);
    if v47 != core::ptr::null_mut__ {
      v63 = *v47;
      *v47 = v63 + -1;
      LORelease();
      if v63 == 1 {
        DataMemoryBarrier(2,1);
        __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map14CowHashMapNodeNtNtBL_5btree11BTreeNodeIdB1M_NtNtBL_9allocator12ArcAllocatorEE9drop_slowCs3D23YHuNlAj_7deltadb((v53 + 0x30) as *mut u64);
      }
      v47 = *(((v53 + 0x38) as *mut u64) as *mut *mut i64);
      v63 = *v47;
      *v47 = v63 + -1;
      LORelease();
      if v63 == 1 {
        DataMemoryBarrier(2,1);
        __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map14CowHashMapNodeuNtNtBL_5btree11BTreeNodeIdNtNtBL_9allocator12ArcAllocatorEE9drop_slowCs3D23YHuNlAj_7deltadb((v53 + 0x38) as *mut u64);
      }
    }
    v63 = *((v53 + 0x48) as *mut i64);
    if v63 != 0 {
      __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtCs2EvyNBZUBuT_17delta_collections5btree20OrderedParentTrackerINtNtBG_13cow_btree_map16CowBTreeMapEntryuNtBE_11BTreeNodeIdENtNtBG_9allocator12ArcAllocatorEECsf6Ugp14WWaS_9delta_app(v63);
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v63,0x58,8);
    }
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v53,0x58,8);
  }
  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v82,0x58,8);
  return;
}