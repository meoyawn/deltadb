// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: thread::delivered_chain_candidates
// Address: 0x1051fb588; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvCsd3o7nXBhynO_6thread26delivered_chain_candidates(mut a0: *mut [u8; 16], mut a1: i64, mut a2: u64, mut a3: u64, mut a4: u64)
{
  let mut v1: u32; // w11
  let mut v2: u32; // s0 | w11
  let mut v3: [u8; 16]; // q0 | stack - 0x340 | stack - 0x4f8 | stack - 0x500 | x8
  let mut v4: [u8; 16]; // d0 | q1 | stack - 0x190 | stack - 0x2b8 | stack - 0x370 | x28
  let mut v5: *mut u8; // stack - 0x1d0 | stack - 0x3c8 | stack - 0x870 | x11 | x13
  let mut v6: [u8; 16]; // q1 | stack - 0x858
  let mut v7: [u8; 40]; // stack - 0x658
  let mut v8: [u8; 40]; // stack - 0x810
  let mut v9: [u8; 40]; // stack - 0x630
  let mut v10: [u8; 40]; // stack - 0x7e8
  let mut v11: [u8; 40]; // stack - 0x608
  let mut v12: [u8; 40]; // stack - 0x7c0
  let mut v13: [u8; 40]; // stack - 0x5e0
  let mut v14: [u8; 40]; // stack - 0x798
  let mut v15: [u8; 16]; // d0 | q0 | stack - 0x190 | stack - 0x2e8 | stack - 0x2f0 | stack - 0x340 | stack - 0x3b0 | w8 | x10 | x13 | x19 | x27 | x8 | x9
  let mut v16: [u8; 40]; // stack - 0x748
  let mut v17: [u8; 40]; // stack - 0x5b8
  let mut v18: [u8; 40]; // stack - 0x770
  let mut v19: [u8; 40]; // stack - 0x568
  let mut v20: [u8; 40]; // stack - 0x720
  let mut v21: [u8; 40]; // stack - 0x540
  let mut v22: [u8; 40]; // stack - 0x6f8
  let mut v23: [u8; 24]; // stack - 0x4e8
  let mut v24: [u64; 33]; // stack - 0x4d0 | w8
  let mut v25: [u8; 16]; // d1 | q0 | q1 | stack - 0x2f0 | stack - 0x340 | x1
  let mut v26: [u8; 16]; // d0 | q0 | stack - 0x2f0 | stack - 0x320 | x1
  let mut v27: i64; // stack - 0x2c0 | stack - 0x378 | stack - 0x8a0 | x12
  let mut v28: i64; // stack - 0x2f0 | stack - 0x3a8 | stack - 0x8a8 | x10
  let mut v29: u64; // d0 | stack - 0x190 | stack - 0x2b8 | stack - 0x2f0 | x9
  let mut v30: u64; // stack - 0x860 | x2
  let mut v31: [u8; 16]; // q1 | stack - 0x6a0 | stack - 0x858
  let mut v32: i64; // d0 | stack - 0x308 | x8
  let mut v33: i64; // stack - 0x500 | x8
  let mut v34: *mut i64; // x0 | x8
  let mut v35: u64; // stack - 0x2e8 | stack - 0x370 | x0 | x27 | x28
  let mut v36: *mut (); // stack - 0x3b8 | x0 | x24
  let mut v37: u32; // w8 | w9
  let mut v38: i64; // stack - 0x2e8 | x19 | x8 | x9
  let mut v39: *mut i64; // stack - 0x2e0 | stack - 0x330 | x25 | x28 | x8
  let mut v40: *mut i64; // stack - 0x188 | stack - 0x2e0 | stack - 0x398 | x25 | x8
  let mut v41: u64; // x8
  let mut v42: i64; // stack - 0x4f0 | x21 | x24 | x26 | x9
  let mut v43: u64; // x9
  let mut v44: i64; // stack - 0x6c0 | x10 | x9
  let mut v45: u64; // x10
  let mut v46: i64; // x11 | x8 | x9
  let mut v47: u32; // w20
  let mut v48: u64; // x23
  let mut v49: u32; // w26
  let mut v50: u8; // h0 | stack - 0x88c | w8
  let mut v51: u8; // s0
  let mut v52: u8; // s0
  let mut v53: u64; // stack - 0x2d0 | stack - 0x388 | stack - 0x8c8 | x14
  let mut v54: u64; // stack - 0x2e8 | stack - 0x3a0 | stack - 0x8c0 | x13
  let mut v55: i64; // stack - 0x390 | stack - 0x8b0 | x1 | x11
  let mut v56: i64; // stack - 0x2f0 | stack - 0x3a8 | stack - 0x8a8 | x1 | x10
  let mut v57: i64; // stack - 0x2c0 | stack - 0x378 | stack - 0x8a0 | x12 | x8
  let mut v58: u64; // stack - 0x3b0 | stack - 0x3c0 | stack - 0x878 | x1 | x15 | x2 | x28 | x9
  let mut v59: [u8; 16]; // q0 | stack - 0x848
  let mut v60: u64; // d0 | stack - 0x838
  let mut v61: u64; // q0 | stack - 0x830
  let mut v62: u64; // d1 | stack - 0x828
  let mut v63: u64; // q1 | stack - 0x820
  let mut v64: u64; // stack - 0x818 | x8
  let mut v65: u64; // stack - 0x518 | stack - 0x6d0 | x8
  let mut v66: u64; // stack - 0x510 | stack - 0x6c8 | x9
  let mut v67: i64; // stack - 0x6c0 | x9
  let mut v68: i64; // stack - 0x6a8 | x0 | x19
  let mut v69: [u8; 16]; // q0 | stack - 0x690 | stack - 0x848
  let mut v70: u64; // d0 | stack - 0x680 | stack - 0x838
  let mut v71: u64; // q0 | stack - 0x678 | stack - 0x830
  let mut v72: u64; // d1 | stack - 0x670 | stack - 0x828
  let mut v73: u64; // q1 | stack - 0x668 | stack - 0x820
  let mut v74: u64; // stack - 0x660 | stack - 0x818 | x8
  let mut v75: [u8; 16]; // q0 | stack - 0x2f0 | stack - 0x590
  let mut v76: u64; // stack - 0x2d0 | stack - 0x570 | x8
  let mut v77: u64; // stack - 0x518 | stack - 0x6d0 | x8
  let mut v78: u64; // stack - 0x510 | stack - 0x6c8 | x9
  let mut v79: i64; // stack - 0x4f8 | x8
  let mut v80: i64; // stack - 0x4f0 | x21 | x8
  let mut v81: *mut u8; // stack - 0x1d0 | stack - 0x3c8 | stack - 0x870 | x11 | x13 | x27
  let mut v82: u64; // stack - 0x3b0 | stack - 0x3c0 | stack - 0x878 | x15 | x2 | x28
  let mut v83: *mut (); // stack - 0x3b8 | x0 | x24
  let mut v84: u64; // stack - 0x3b0 | stack - 0x3c0 | stack - 0x878 | x15 | x2 | x28
  let mut v85: u64; // stack - 0x2e8 | stack - 0x3a0 | stack - 0x8c0 | x13
  let mut v86: *mut i64; // stack - 0x2e0 | stack - 0x398 | x25
  let mut v87: i64; // stack - 0x390 | stack - 0x8b0 | x11
  let mut v88: u64; // stack - 0x2d0 | stack - 0x388 | stack - 0x8c8 | x14
  let mut v89: u64; // stack - 0x2c8 | stack - 0x380 | x8
  let mut v90: [u8; 16]; // q0 | stack - 0x360
  let mut v91: i64; // d1 | stack - 0x350
  let mut v92: i64; // q1 | stack - 0x348
  let mut v93: *mut i64; // stack - 0x2e0 | stack - 0x330 | x8 | x9
  let mut v94: *mut i64; // stack - 0x2e0 | stack - 0x310 | x8 | x9
  let mut v95: i64; // q0 | stack - 0x300
  let mut v96: i64; // stack - 0x2f8 | x10 | x8
  let mut v97: *mut i64; // stack - 0x2e0 | stack - 0x330 | x0 | x25 | x28 | x8 | x9
  let mut v98: u32; // stack - 0x2d8
  let mut v99: u32; // stack - 0x2d4
  let mut v100: u64; // stack - 0x2d0 | x14 | x8
  let mut v101: u64; // stack - 0x2c8 | x8
  let mut v102: i64; // stack - 0x2c0 | x12
  let mut v103: u64; // d0 | stack - 0x2b8
  let mut v104: *mut i64; // q0 | stack - 0x2b0
  let mut v105: *mut u8; // stack - 0x1d0 | stack - 0x3c8 | stack - 0x870 | x11 | x13
  let mut v106: i64; // stack - 0x1c8 | stack - 0x888 | x0 | x9
  let mut v107: u64; // stack - 0x1c0 | stack - 0x880 | x3 | x8
  let mut v108: u64; // stack - 0x1b8 | x1 | x21 | x22 | x27 | x28 | x8
  let mut v109: *mut u64; // stack - 0x1b0 | x8
  let mut v110: *mut u8; // stack - 0x1a8 | x27
  let mut v111: *mut u8; // stack - 0x1a0 | x8
  let mut v112: *mut i64; // q0 | stack - 0x188 | stack - 0x2b0 | x8
  let mut v113: *mut i64; // stack - 0x180 | stack - 0x8b8 | x25
  let mut v114: u32; // stack - 0x178
  
  v30 = a3;
  __RNvMsA_Cs4f27QHmVCtk_11comment_setINtB5_10CommentSetNtCse3SEa0eTeop_9selection10DiffAnchorE8snapshotCsd3o7nXBhynO_6thread(v6,a1 + 0x3f0,a4);
  v70 = v60;
  v71 = v61;
  v72 = v62;
  v73 = v63;
  v74 = v64;
  v31._0_16_ = v6._0_16_;
  v69._0_16_ = v59._0_16_;
  __RNvXsk_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_5BTreeNtNtCs3D23YHuNlAj_7deltadb15file_tree_state9ChildEdgeNtNtB7_9allocator12ArcAllocatorENtNtCs8Mbv00yxnRz_4core5clone5Clone5cloneCsd3o7nXBhynO_6thread(v7,v8);
  __RNvXsk_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_5BTreeNtNtCs3D23YHuNlAj_7deltadb13worktree_text20InsertionExtentEntryNtNtB7_9allocator12ArcAllocatorENtNtCs8Mbv00yxnRz_4core5clone5Clone5cloneCsd3o7nXBhynO_6thread(v9,v10);
  __RNvXsk_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_5BTreeNtNtCs3D23YHuNlAj_7deltadb13worktree_text20InsertionExtentEntryNtNtB7_9allocator12ArcAllocatorENtNtCs8Mbv00yxnRz_4core5clone5Clone5cloneCsd3o7nXBhynO_6thread(v11,v12);
  __RNvXsk_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_5BTreeNtNtCs3D23YHuNlAj_7deltadb15file_tree_state9ChildEdgeNtNtB7_9allocator12ArcAllocatorENtNtCs8Mbv00yxnRz_4core5clone5Clone5cloneCsd3o7nXBhynO_6thread(v13,v14);
  __RNvXsk_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_5BTreeNtNtCs3D23YHuNlAj_7deltadb15file_tree_state9ChildEdgeNtNtB7_9allocator12ArcAllocatorENtNtCs8Mbv00yxnRz_4core5clone5Clone5cloneCsd3o7nXBhynO_6thread(v15,v16);
  __RNvXsk_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_5BTreeNtNtCs3D23YHuNlAj_7deltadb15file_tree_state9ChildEdgeNtNtB7_9allocator12ArcAllocatorENtNtCs8Mbv00yxnRz_4core5clone5Clone5cloneCsd3o7nXBhynO_6thread(v17,v18);
  __RNvXsk_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_5BTreeNtNtCs3D23YHuNlAj_7deltadb15file_tree_state9ChildEdgeNtNtB7_9allocator12ArcAllocatorENtNtCs8Mbv00yxnRz_4core5clone5Clone5cloneCsd3o7nXBhynO_6thread(v19,v20);
  v75._0_16_ = v15._0_16_;
  v76 = v100;
  __RNvXsk_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_5BTreeNtNtCs3D23YHuNlAj_7deltadb13worktree_text20InsertionExtentEntryNtNtB7_9allocator12ArcAllocatorENtNtCs8Mbv00yxnRz_4core5clone5Clone5cloneCsd3o7nXBhynO_6thread(v21,v22);
  v77 = v65;
  v78 = v66;
  v33 = 0;
  v79 = 8;
  v80 = 0;
  v34 = (v68 + 0x10) as *mut i64;
  if *v34 != 0 { // branch-flip
    v42 = *((v68 + 0x18) as *mut i64);
    v38 = *((v68 + 0x30) as *mut i64);
    v39 = v97;
  }
  else {
    v34 = __RINvMNtNtCs8Mbv00yxnRz_4core4cell4onceINtB3_8OnceCellINtNtCs2EvyNBZUBuT_17delta_collections5btree5BTreeINtCs4f27QHmVCtk_11comment_set19IndexedCommentChainNtCse3SEa0eTeop_9selection10DiffAnchorENtNtBU_9allocator11RcAllocatorEE8try_initNCINvB2_11get_or_initNCNvMsC_B1G_INtB1G_18CommentSetSnapshotB2s_E11chain_index0E0zECsd3o7nXBhynO_6thread(v34,v6) as *mut i64;
    v42 = *((v68 + 0x18) as *mut i64);
    v38 = *((v68 + 0x30) as *mut i64);
    v39 = v97;
  }
  v97 = v34;
  if v42 != 0 { // branch-flip
    if v38 != 0 {
// label_1051fbe0c:
      v97 = v39;
      __RNvNtCs8Mbv00yxnRz_4core9panicking9panic_fmt(0x1090e660f,0x5b,0x1098a5d68);
      __RNvNtCs8Mbv00yxnRz_4core6option13expect_failed(_an_indexed_comment_chain_is_never_emptythe_chain_index_only_contains_present_comments_,0x27,0x1098a9ad0); // return-dupe, warn: funcboundflow: fall-through reached the next function entry; truncating flow here
    }
    v15._0_8_ = 0;
    v38 = v68 + 0x18;
  }
  else {
    v15._0_8_ = 1;
    if v38 == 0 {
      v15._0_8_ = 2;
    }
  }
  v98 = 0;
  v15._8_8_ = v38;
  __RNvMsp_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_11BTreeCursorINtCs4f27QHmVCtk_11comment_set19IndexedCommentChainNtCse3SEa0eTeop_9selection10DiffAnchorEuNtNtB7_9allocator11RcAllocatorE13seek_to_startCsd3o7nXBhynO_6thread(v15);
  memcpy(v23,v15,0x120);
  v81 = v6;
  if v24[0] as u32 != 0 {
    v48 = 1;
    loop {
      v34 = *((v24 as i64 + ((v24[0] as u32) as u64 * 2 + -1) * 2 * 4) as *mut *mut i64);
      if (*v34 != 1 || (v43 = *((v24 as i64 + (v24[0] as u32) as u64 * 4 * 4) as *mut u64), *(&mut v34[0x263] as *mut u32) <= v43)) {
        break;
      }
      __RNvMsp_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_11BTreeCursorINtCs4f27QHmVCtk_11comment_set19IndexedCommentChainNtCse3SEa0eTeop_9selection10DiffAnchorEuNtNtB7_9allocator11RcAllocatorE4nextCsd3o7nXBhynO_6thread(v23);
      v5 = v81;
      v38 = v34[v43 * 0x41 + 0x2a0];
      if v38 != 0 { // branch-flip
        v37 = *((v38 + 0x10) as *mut u32);
        while v37 & 1 == 0 {
          if *((v38 + 0x2628) as *mut i32) == 0 {
            __RNvNtCs8Mbv00yxnRz_4core6option13expect_failed(_an_indexed_comment_chain_is_never_emptythe_chain_index_only_contains_present_comments_,0x27,0x1098a9ad0);
          }
          v38 = *((v38 + 0x2630) as *mut i64);
          v37 = *((v38 + 0x10) as *mut u32);
        }
        if *((v38 + 0x2628) as *mut i32) == 0 {
          __RNvNtCs8Mbv00yxnRz_4core6option13expect_failed(_an_indexed_comment_chain_is_never_emptythe_chain_index_only_contains_present_comments_,0x27,0x1098a9ad0);
        }
        v38 += 0x2630;
      }
      else {
        if v34[v43 * 0x41 + 0x2a3] == 0 {
          __RNvNtCs8Mbv00yxnRz_4core6option13expect_failed(_an_indexed_comment_chain_is_never_emptythe_chain_index_only_contains_present_comments_,0x27,0x1098a9ad0);
        }
        v38 = v34[v43 * 0x41 + 0x2a2];
      }
      v37 = 0;
      v42 = *((v38 + 0x80) as *mut i64);
      v38 = *((v38 + 0x88) as *mut i64);
      v49 = v42 as i32;
      v47 = ((v42 as u64) >> 0x20) as u32;
      v1 = v47 ^ (((v49 * 0x27220a95) as u32) >> 0x1b | v49 * -0x1bbead60);
      v1 = v38 as u32 ^ (v1 * 0x27220a95 >> 0x1b | v1 * -0x1bbead60);
      v46 = *((v67 + 0x10) as *mut i64);
      v44 = v67;
      while v46 == 0 {
        v2 = 1 << (((((v38 as u64) >> 0x20) as u32 ^ (v1 * 0x27220a95 >> 0x1b | v1 * -0x1bbead60)) * 0x27220a95 >> ((v37 & 0x1f) as u64) & 0x1f) as u64);
        if *((v44 + 0x120) as *mut u32) & v2 == 0 {
          /* kuna: unstructured goto to label_1051fb780 */ panic!("kuna: unstructured goto to label_1051fb780");
        }
        v2 = *((v44 + 0x120) as *mut u32) & v2 - 1;
        v50 = POPCOUNT((v2 >> 8) as u8);
        v51 = POPCOUNT((v2 >> 0x10) as u8);
        v52 = POPCOUNT((v2 >> 0x18) as u8);
        v44 = *((v44 + CONCAT41(CONCAT13(v52,CONCAT12(v51,CONCAT11(v50,POPCOUNT(v2 as u8)))) >> 8,POPCOUNT(v2 as u8) + v50 + v51 + v52) as u64 * 8 + 0x20) as *mut i64);
        v37 += 5;
        v46 = *((v44 + 0x10) as *mut i64);
      }
      if v46 != 1 { // branch-flip
        v39 = (*((v44 + 0x20) as *mut i64) + 0x4a8) as *mut i64;
        v46 = *((v44 + 0x28) as *mut i64) * 0x4c0;
        loop {
          if v46 == 0 {
            /* kuna: unstructured goto to label_1051fb780 */ panic!("kuna: unstructured goto to label_1051fb780");
          }
          v44 = *v39;
          v40 = &mut v39[1];
          v46 -= 0x4c0;
          v39 = &mut v39[0x98];
          if !(*v40 != v38 || v44 != v42) {
            break;
          }
        }
      }
      else {
        v45 = *((v44 + 0x1318) as *mut u64);
        if 5 <= v45 { // branch-flip
          v46 = *((v44 + 0x18) as *mut i64);
          v45 = *((v44 + 0x20) as *mut u64);
        }
        else {
          v46 = v44 + 0x18;
        }
        v39 = (v46 + 0x4a8) as *mut i64;
        v46 = v45 * 0x4c0;
        loop {
          if v46 == 0 {
            /* kuna: unstructured goto to label_1051fb780 */ panic!("kuna: unstructured goto to label_1051fb780");
          }
          v44 = *v39;
          v40 = &mut v39[1];
          v46 -= 0x4c0;
          v39 = &mut v39[0x98];
          if !(*v40 != v38 || v44 != v42) {
            break;
          }
        }
      }
      v50 = *(&mut v39[-0xd4] as *mut u8);
      if v50 != 0x2 { // branch-flip
        v58 = v39[-0xd0];
        if (v58 as i64) < 0 {
          v48 = 0;
// label_1051fbe00:
          __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(v48,v58);
          v39 = v97;
          /* kuna: unstructured goto to label_1051fbe0c */ panic!("kuna: unstructured goto to label_1051fbe0c");
        }
        if v58 != 0 { // branch-flip
          v42 = v39[-0xd1];
          __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
          v36 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v58,1) as *mut ();
          if v36 == core::ptr::null_mut__ {
            /* kuna: unstructured goto to label_1051fbe00 */ panic!("kuna: unstructured goto to label_1051fbe00");
          }
          memcpy(v36,(v42 + 0x10) as *mut (),v58);
          if v39[-299] != 2 {
            /* kuna: unstructured goto to label_1051fba64 */ panic!("kuna: unstructured goto to label_1051fba64");
          }
// label_1051fba0c:
          v55 = 0;
          v89 = 0;
          v56 = 0;
          v57 = -1;
          v54 = 1;
          v53 = 1;
          v40 = core::ptr::null_mut__;
        }
        else {
          v36 = 0x1 as *mut ();
          if v39[-299] == 2 {
            /* kuna: unstructured goto to label_1051fba0c */ panic!("kuna: unstructured goto to label_1051fba0c");
          }
// label_1051fba64:
          __RNvNtCsd3o7nXBhynO_6thread7comment20file_comment_context(v15,&mut v39[-299],1);
          v55 = CONCAT44(v99,v98);
          v29 = v103;
          v112 = v104;
          v89 = v101;
          v56 = v15._0_8_;
          v57 = v102;
          v54 = v15._8_8_;
          v53 = v100;
          v40 = v97;
        }
        v90._0_16_ = *(&mut v39[-0xd5] as *mut [u8; 16]);
        v91 = v39[-0xd3];
        v92 = v39[-0xd2];
        v4._8_8_ = v112 as u64;
        v4._0_8_ = v29;
        v82 = v58;
        v83 = v36;
        v84 = v58;
        v28 = v56;
        v85 = v54;
        v86 = v40;
        v87 = v55;
        v88 = v53;
        v27 = v57;
        if v57 != -1 { // branch-flip
          __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(v15,&mut v27);
          if v15._0_8_ == -1 {
            /* kuna: unstructured goto to label_1051fbb24 */ panic!("kuna: unstructured goto to label_1051fbb24");
          }
          v25._0_16_ = v15._0_16_;
          v93 = v97;
        }
        else {
// label_1051fbb24:
          v25._0_8_ = 0xffffffffffffffff;
        }
        if v40 != core::ptr::null_mut__ {
          __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(v15,&mut v28);
          if v15._0_8_ != -1 {
            v26._0_16_ = v15._0_16_;
            v94 = v97;
            /* kuna: unstructured goto to label_1051fbb80 */ panic!("kuna: unstructured goto to label_1051fbb80");
          }
        }
// label_1051fbb78:
        v26._0_8_ = 0xffffffffffffffff;
      }
      else {
        v82 = 0xffffffffffffffff;
        __RNvCse3SEa0eTeop_9selection17main_buffer_range(v15,&mut v39[-0xfb],a2);
        if v15._0_4_ & 1 == 0 {
          v58 = 0xffffffffffffffff;
          v25._0_8_ = 0xffffffffffffffff;
          /* kuna: unstructured goto to label_1051fbb78 */ panic!("kuna: unstructured goto to label_1051fbb78");
        }
        v39 = v97;
        v35 = v15._8_8_;
        __RNvMsB_NtCs3D23YHuNlAj_7deltadb6clientNtB5_14BufferSnapshot15slice_to_string(v25,a2,v15._8_8_,v97);
        v35 = __RNvMsB_NtCs3D23YHuNlAj_7deltadb6clientNtB5_14BufferSnapshot17line_start_offset(a2,v35);
        __RNvMsB_NtCs3D23YHuNlAj_7deltadb6clientNtB5_14BufferSnapshot15slice_to_string(v26,a2,v35,__RNvMsB_NtCs3D23YHuNlAj_7deltadb6clientNtB5_14BufferSnapshot15line_end_offset(a2,v39));
        v58 = 0xffffffffffffffff;
      }
// label_1051fbb80:
      if v34[v43 * 0x41 + 0x2a0] != 0 { // branch-flip
        v40 = v34[v43 * 0x41 + 0x2a4] as *mut i64;
        if v34[v43 * 0x41 + 0x2a1] != 0 { // branch-flip
          v39 = v97;
          if v40 != core::ptr::null_mut__ {
            /* kuna: unstructured goto to label_1051fbe0c */ panic!("kuna: unstructured goto to label_1051fbe0c");
          }
          v29 = 0;
          v40 = &mut v34[v43 * 0x41 + 0x2a1];
        }
        else {
          v29 = 1;
          if v40 == core::ptr::null_mut__ {
            v29 = 2;
          }
        }
        v114 = 0;
        v112 = v40;
        v113 = &mut v34[v43 * 0x41 + 0x2a0];
        __RNvMsp_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_11BTreeCursorNtCs4f27QHmVCtk_11comment_set20IndexedCommentMemberuNtNtB7_9allocator11RcAllocatorE13seek_to_startCsd3o7nXBhynO_6thread(&mut v29);
        memcpy(v15,&mut v29,0x120);
      }
      else {
        v97 = (v34[v43 * 0x41 + 0x2a2] + v34[v43 * 0x41 + 0x2a3] * 0x90) as *mut i64;
        v15._8_8_ = v34[v43 * 0x41 + 0x2a2];
        v15._0_8_ = 0xffffffffffffffff;
      }
      v109 = &mut v30;
      v111 = v31;
      v105 = v5;
      v106 = a1;
      v107 = a4;
      v108 = a2;
      v110 = v6;
      __RNvXNtNtCshxvaOLs88l5_5alloc3vec21spec_from_iter_nestedINtB4_3VecNtNtB6_6string6StringEINtB2_18SpecFromIterNestedB11_INtNtNtNtCs8Mbv00yxnRz_4core4iter8adapters10filter_map9FilterMapINtNtB1W_6filter6FilterIB1S_INtCs4f27QHmVCtk_11comment_set22CommentChainMemberIterNtB3o_20IndexedCommentMemberENCNvMsp_B3o_INtB3o_15CommentChainRefNtCse3SEa0eTeop_9selection10DiffAnchorE7members0ENCNvCsd3o7nXBhynO_6thread26delivered_chain_candidatess3_0ENCB65_s4_0EE9from_iterB67_(&mut v32,v15);
      if v96 != 0 { // branch-flip
        if v50 != 0x2 {
          v35 = v4._0_8_;
          v15._8_8_ = v84;
          v15._0_8_ = v83 as u64;
          if v56 != 0 {
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v54,v56,1);
          }
          if v55 != 0 {
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v53,v55,1);
          }
          if ((v57 - 1) as u64) <= 0xfffffffffffffffd {
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v35,v57,1);
          }
          v29 = v15._0_8_;
          v112 = v15._8_8_ as *mut i64;
        }
        v42 = v80;
        v15._8_8_ = v112 as u64;
        v15._0_8_ = v29;
        if v80 == v33 {
          __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map12HashMapEntryNtNtCsd3o7nXBhynO_6thread9subagents14AgentMessageIdNtB1S_30PendingSubagentCompletionMergeEE8grow_oneB1U_(&mut v33);
        }
        v34 = (v79 + v42 * 0x70) as *mut i64;
        *v34 = v32;
        v34[1] = v95;
        v34[2] = v96;
        v34[3] = v58;
        v34[4] = v15._0_8_;
        v34[5] = v15._8_8_;
        v34[6] = v25._0_8_;
        v34[7] = v25._8_8_;
        v34[8] = v93 as i64;
        v34[9] = v26._0_8_;
        v34[10] = v26._8_8_;
        v34[0xb] = v94 as i64;
        *(&mut v34[0xc] as *mut i32) = v49;
        *((v34 as i64 + 100) as *mut u32) = v47;
        v34[0xd] = v38;
        v80 = v42 + 1;
      }
      else {
        if v32 != 0 {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v95,v32 * 0x18,8);
        }
        if 0xfffffffffffffffe <= ((v26._0_8_ - 1) as u64) { // branch-flip
          v3._0_16_ = v25._0_16_;
        }
        else {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v26._8_8_,v26._0_8_,1);
          v3._0_16_ = v25._0_16_;
        }
        v41 = v25._0_8_ - 1;
        v25._0_16_ = v3._0_16_;
        if (v41 as u64) <= 0xfffffffffffffffd {
          v25._8_8_ = SUB168(v3._0_16_ >> 0x40,0);
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v25._8_8_,v25._0_8_,1);
        }
        if v50 != 0x2 {
          if v58 != 0 {
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v83,v58,1);
          }
          if v56 != 0 {
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v54,v56,1);
          }
          if v55 != 0 {
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v53,v55,1);
          }
          if (v57 != -1 && (v57 != 0)) {
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v4._0_8_,v57,1);
          }
        }
      }
// label_1051fb780:
      if !(v24[0] as u32 != 0) {
        break;
      }
    }
  }
  v3._8_8_ = v79;
  v3._0_8_ = v33;
  *a0 = v3._0_16_;
  *(a0[1] as *mut i64) = v80;
  __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCs3D23YHuNlAj_7deltadb6client14BufferSnapshotECsd3o7nXBhynO_6thread(v31);
  __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtCs4f27QHmVCtk_11comment_set18CommentSetSnapshotNtCse3SEa0eTeop_9selection10DiffAnchorEECsd3o7nXBhynO_6thread(v6);
  return;
}
