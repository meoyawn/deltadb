// Kuna 1.906 unsafe Rust pseudocode, not original or necessarily buildable source.
// Binary SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// Address: 0x1029c555c
// Symbol: __RNvMs0_NtCs8IpwkmZUuEM_11thread_view17user_message_railNtB5_14MarkerComments7refresh
// Demangled: <thread_view::user_message_rail::MarkerComments>::refresh

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMs0_NtCs8IpwkmZUuEM_11thread_view17user_message_railNtB5_14MarkerComments7refresh(mut a0: *mut i64, mut a1: i64) -> bool
{
  let mut v1: *mut u64; // x0 | x2
  let mut v2: u32; // w11 | w9
  let mut v3: *mut i64; // tmp
  let mut v4: *mut u64; // tmp
  let mut v5: u32; // s0 | w11 | w13 | w14
  let mut v6: u64; // tmp
  let mut v7: [u8; 16]; // q0 | q1 | ram 0x1096526a8 | ram 0x1096526b0 | stack - 0x1130 | stack - 0x1180 | stack - 0x13d0 | x1:x0
  let mut v8: [u8; 16]; // q0 | stack - 0x1158
  let mut v9: [u8; 16]; // q1 | stack - 0x1148 | stack - 0x1150
  let mut v10: [u8; 16]; // q0 | stack - 0x10d8 | stack - 0x1120
  let mut v11: [u8; 16]; // stack - 0x10f8
  let mut v12: [u8; 16]; // stack - 0x10f8
  let mut v13: [u8; 16]; // stack - 0x10f8
  let mut v14: [u8; 16]; // stack - 0x10f8
  let mut v15: [u8; 16]; // stack - 0x1138
  let mut v16: u64; // stack - 0x10f8 | stack - 0x1140 | x20 | x24
  let mut v17: u64; // stack - 0x1138 | x21
  let mut v18: [u8; 16]; // q0 | ram 0x1096526a0 | stack - 0x10f8 | stack - 0x1100 | w8 | x19 | x24 | x8 | x9
  let mut v19: [u8; 72]; // stack - 0x1370
  let mut v20: *mut i64; // stack - 0x11b0 | stack - 0xf40 | x19
  let mut v21: *mut i64; // stack - 0x11b8 | stack - 0xf48 | x10 | x19 | x22 | x8
  let mut v22: [u8; 16]; // q0 | q1 | ram 0x1096526a0 | stack - 0x1100 | stack - 0x1140 | stack - 0x13b8 | w8 | x20 | x21 | x8 | x9
  let mut v23: [u8; 336]; // stack - 0x1328
  let mut v24: i64; // stack - 0x11a8 | x8
  let mut v25: *mut i64; // d0 | ram 0x109652698 | stack - 0x1190 | stack - 0x13c0 | x21 | x22 | x9
  let mut v26: i64; // d0 | stack - 0x1170 | x23
  let mut v27: *mut i64; // stack - 0x10e0 | stack - 0x1160 | stack - 0x13a0 | x19 | x25 | x9
  let mut v28: *mut i64; // d2 | stack - 0x10e0 | stack - 0x1160 | stack - 0x13a0 | x19 | x25 | x9
  let mut v29: bool; // cy | tmpcy
  let mut v30: bool; // tmpzr | w19 | zr
  let mut v31: i32; // w0
  let mut v32: u32; // w0 | w12 | w26 | w8
  let mut v33: *mut i64; // x0 | x12 | x24 | x9
  let mut v34: i64; // d0 | d1 | x0 | x1 | x17 | x20 | x8
  let mut v35: u8; // w1 | w3
  let mut v36: u8; // b1 | d1 | h1 | s1 | w4
  let mut v37: i64; // d0 | stack - 0x1170 | x23 | x7 | x9
  let mut v38: i64; // d0 | stack - 0x10c0 | stack - 0x10e8 | stack - 0x1148 | stack - 0x1178 | stack - 0x13a8 | tmp_ldxn | x0 | x1 | x10 | x11 | x19 | x20 | x22 | x26 | x8
  let mut v39: i64; // d0 | d1 | x1 | x10 | x11 | x12 | x14 | x15 | x8
  let mut v40: *mut i64; // x20 | x21 | x24 | x27 | x8 | x9
  let mut v41: *mut i64; // stack - 0x11b0 | x10 | x19 | x2 | x20 | x21 | x8
  let mut v42: i64; // x8
  let mut v43: i64; // x9
  let mut v44: i64; // x9
  let mut v45: i64; // x9
  let mut v46: i64; // x9
  let mut v47: u64; // stack - 0x1398 | x10 | x12 | x13 | x23 | x24 | x9
  let mut v48: u64; // x12 | x14 | x16 | x4 | x9
  let mut v49: i64; // stack - 0x11d8 | x10
  let mut v50: *mut i64; // x10 | x27
  let mut v51: *mut u64; // stack - 0x11a0 | x10 | x11 | x13 | x15
  let mut v52: *mut u64; // stack - 0x11a0 | x10 | x13 | x15
  let mut v53: u64; // d1 | x11 | x14 | x16 | x2 | x3 | x4
  let mut v54: i64; // d0 | x11 | x12 | x13
  let mut v55: *mut u64; // stack - 0x11a0 | x10 | x13 | x15
  let mut v56: i64; // x12 | x14
  let mut v57: u64; // d0 | x10 | x11 | x12 | x14 | x9
  let mut v58: u64; // q0 | stack - 0x1168 | x14 | x19
  let mut v59: *mut [u8; 16]; // x19
  let mut v60: *mut i64; // stack - 0x10e0 | stack - 0x1160 | stack - 0x11b8 | stack - 0x13a0 | x10 | x16 | x17 | x19 | x20 | x21 | x22 | x25 | x28 | x8 | x9
  let mut v61: u64; // x10 | x12 | x14 | x16 | x21
  let mut v62: u8; // b0 | d0 | h0 | h2 | s0 | w22
  let mut v63: *mut i64; // d0 | ram 0x109652698 | stack - 0x10e0 | stack - 0x1160 | stack - 0x1190 | stack - 0x11b8 | stack - 0x13a0 | stack - 0x13c0 | x10 | x19 | x20 | x21 | x22 | x23 | x25 | x8 | x9
  let mut v64: *mut i64; // d0 | ram 0x109652698 | stack - 0x13c0 | x10 | x11 | x16 | x17 | x21 | x22 | x24 | x8 | x9
  let mut v65: *mut i64; // x10 | x24
  let mut v66: *mut [u8; 16]; // x20 | x25
  let mut v67: [u8; 16]; // d0 | q0
  let mut v68: i64; // d0 | q0 | ram 0x1096526a0 | stack - 0x13b8 | x1 | x10 | x12 | x19 | x8
  let mut v69: u8; // h0
  let mut v70: u8; // s0
  let mut v71: u8; // s0
  let mut v72: [u8; 16]; // d1 | q1
  let mut v73: u64; // d1
  let mut v74: u64; // d1 | d2
  let mut v75: u8; // s2
  let mut v76: u8; // s2
  let mut v77: u8; // d2
  let mut v78: u8; // d2
  let mut v79: u8; // d2
  let mut v80: u8; // d2
  let mut v81: u64; // stack - 0x10f0 | stack - 0x13d8 | x8
  let mut v82: i64; // stack - 0x10f8 | stack - 0x13b0 | x27 | x9
  let mut v83: i64; // stack - 0x11d8 | x10 | x9
  let mut v84: *mut u64; // stack - 0x11a0 | x10 | x13 | x15
  let mut v85: i64; // stack - 0x1198 | x13
  let mut v86: i64; // q0 | ram 0x1096526a0 | stack - 0x1188 | stack - 0x13b8 | x9
  let mut v87: [u8; 16]; // q0 | q1 | stack - 0x1130 | stack - 0x1180 | stack - 0x13d0 | x19 | x8
  let mut v88: u64; // q0 | stack - 0x1168 | x19
  let mut v89: i64; // stack - 0x10f8 | stack - 0x1158 | stack - 0x13b0 | x27 | x9
  let mut v90: u64; // stack - 0x10f0 | stack - 0x1150 | stack - 0x13d8 | x8
  let mut v91: i64; // stack - 0x10c0 | stack - 0x10e8 | stack - 0x1148 | stack - 0x13a8 | x1 | x20 | x26
  let mut v92: [u8; 16]; // q0 | q1 | stack - 0x10e8 | stack - 0x10f0 | stack - 0x1130 | stack - 0x1180 | stack - 0x13d0 | x14 | x8 | x9
  let mut v93: *mut i64; // stack - 0x10d0 | stack - 0x1110 | x8
  let mut v94: u64; // d1 | ram 0x1096526a8 | stack - 0x10f0 | x8
  let mut v95: i64; // q1 | ram 0x1096526b0 | stack - 0x10e8 | x20
  let mut v96: u64; // q2 | stack - 0x10d8 | x9
  let mut v97: *mut i64; // d3 | stack - 0x10d0 | x10 | x8
  let mut v98: i64; // q3 | stack - 0x10c8 | x8
  let mut v99: [u8; 16]; // q0 | stack - 0x10c0 | stack - 0x10e8 | stack - 0x1148 | stack - 0x13a8 | x1 | x20 | x26
  let mut v100: [u8; 16]; // q1 | stack - 0x10b0
  let mut v101: [u8; 16]; // q2 | stack - 0x10a0
  let mut v102: [u8; 16]; // q3 | stack - 0x1090
  let mut v103: i64; // stack - 0x1080 | x8
  let mut v104: i64; // stack - 0x1078 | x10
  let mut v105: u64; // stack - 0x1060
  let mut v106: *mut i64; // stack - 0xf48 | x22
  let mut v107: *mut i64; // stack - 0xf40 | x19
  
  v105 = 0;
  __RINvMsV_NtCs3D23YHuNlAj_7deltadb6clientINtB6_7ReplicaNtCsd3o7nXBhynO_6thread10ThreadDataE6updateTINtCs4f27QHmVCtk_11comment_set18CommentSetSnapshotNtCse3SEa0eTeop_9selection10DiffAnchorEINtNtB6_3map11MapSnapshotNtB1A_9CommentIdNtNtB8_13buffer_anchor12BufferAnchorEIB2Z_B3D_B3n_EENCNvMs0_NtCs8IpwkmZUuEM_11thread_view17user_message_railNtB4B_14MarkerComments7refresh0EB4D_(v18,a1 + 0x10);
  memcpy(v19,v18,0x1b8);
  v21 = v106;
  v20 = v107;
  if *(&mut a0[0x44] as *mut u8) == 0xff {
    /* kuna: unstructured goto to label_1029c5850 */ panic!("kuna: unstructured goto to label_1029c5850");
  }
  v64 = a0[0x8a] as *mut i64;
  v63 = a0[0x8b] as *mut i64;
  v31 = __RNvMsB_NtCs3D23YHuNlAj_7deltadb6clientNtB5_14BufferSnapshot6ptr_eq(&mut a0[0x43],v19);
  v38 = a0[0x76];
  if ((v64 == v106 && v63 == v107) && v31 != 0) && v38 == v83 {
    v38 = *v107;
    *v107 = v38 + -1;
    LORelease();
    if v38 == 1 {
      DataMemoryBarrier(2,1);
      __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map14CowHashMapNodeNtCs4f27QHmVCtk_11comment_set9CommentIdNtNtCs3D23YHuNlAj_7deltadb13buffer_anchor12BufferAnchorNtNtBL_9allocator12ArcAllocatorEE9drop_slowCsd3o7nXBhynO_6thread(&mut v20);
    }
    v38 = *v21;
    *v21 = v38 + -1;
    LORelease();
    if v38 == 1 {
      DataMemoryBarrier(2,1);
      __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map14CowHashMapNodeNtCs4f27QHmVCtk_11comment_set9CommentIdNtNtCs3D23YHuNlAj_7deltadb13buffer_anchor12BufferAnchorNtNtBL_9allocator12ArcAllocatorEE9drop_slowCsd3o7nXBhynO_6thread(&mut v21);
    }
    __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtCs4f27QHmVCtk_11comment_set18CommentSetSnapshotNtCse3SEa0eTeop_9selection10DiffAnchorEECs8IpwkmZUuEM_11thread_view(v19);
    return 0;
  }
  if ((v64 != v106 || (v63 != v107)) || (*(&mut a0[0x44] as *mut u8) == 0xff)) {
    /* kuna: unstructured goto to label_1029c5850 */ panic!("kuna: unstructured goto to label_1029c5850");
  }
  v18._0_16_ = ZEXT816(8) << 0x40;
  v95 = 0;
  v94 = 0;
  v97 = core::ptr::null_mut__;
  v28 = 0x8 as *mut i64;
  v96 = 0;
  v30 = v83 != v38;
  if v30 {
    v68 = v83 + 0x10;
    __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map12HashMapEntryNtCs4f27QHmVCtk_11comment_set9CommentIdNtNtBR_5btree11BTreeNodeIdEE8grow_oneCsd3o7nXBhynO_6thread(v18);
    *(v18._8_8_ as *mut u64) = 0;
    *((v18._8_8_ + 8) as *mut u64) = 0;
    *((v18._8_8_ + 0x10) as *mut i64) = v68;
    *((v18._8_8_ + 0x18) as *mut i64) = v38 + 0x10;
  }
  v94 = CONCAT71(0,v30);
  v92._8_8_ = v95;
  v92._0_8_ = v94;
  v22._0_16_ = v18._0_16_;
  v10._8_8_ = v96;
  v10._0_8_ = v28 as u64;
  v93 = v97;
  __RNvXso_NtCs2EvyNBZUBuT_17delta_collections12cow_hash_mapINtB5_12ChangesSinceNtCs4f27QHmVCtk_11comment_set9CommentIdINtB1e_7CommentNtCse3SEa0eTeop_9selection10DiffAnchorENtNtB7_9allocator12ArcAllocatorENtNtNtNtCs8Mbv00yxnRz_4core4iter6traits8iterator8Iterator4nextCs8IpwkmZUuEM_11thread_view(v18,v22);
  v82 = v43;
  while v18._0_8_ != -1 {
    v16 = v18._8_8_;
    if (v18._0_8_ != 2 || (__RNvXs15_Cs4f27QHmVCtk_11comment_setINtB6_7CommentNtCse3SEa0eTeop_9selection10DiffAnchorENtNtCs8Mbv00yxnRz_4core3cmp9PartialEq2eqCs8IpwkmZUuEM_11thread_view(v94,v95) & 1 == 0)) {
      v32 = 0;
      v2 = *((v16 + 4) as *mut u32) ^ (((*(v16 as *mut i32) * 0x27220a95) as u32) >> 0x1b | *(v16 as *mut i32) * -0x1bbead60);
      v2 = *((v16 + 8) as *mut u32) ^ (v2 * 0x27220a95 >> 0x1b | v2 * -0x1bbead60);
      v38 = v21[2];
      v63 = v21;
      while v38 == 0 {
        v5 = 1 << (((*((v16 + 0xc) as *mut u32) ^ (v2 * 0x27220a95 >> 0x1b | v2 * -0x1bbead60)) * 0x27220a95 >> ((v32 & 0x1f) as u64) & 0x1f) as u64);
        if *(&mut v63[0x24] as *mut u32) & v5 == 0 {
          /* kuna: unstructured goto to label_1029c56fc */ panic!("kuna: unstructured goto to label_1029c56fc");
        }
        v5 = *(&mut v63[0x24] as *mut u32) & v5 - 1;
        v69 = POPCOUNT((v5 >> 8) as u8);
        v70 = POPCOUNT((v5 >> 0x10) as u8);
        v71 = POPCOUNT((v5 >> 0x18) as u8);
        v32 += 5;
        v63 = v63[CONCAT41(CONCAT13(v71,CONCAT12(v70,CONCAT11(v69,POPCOUNT(v5 as u8)))) >> 8,POPCOUNT(v5 as u8) + v69 + v70 + v71) as u64 + 4] as *mut i64;
        v38 = v63[2];
      }
      if v38 != 1 { // branch-flip
        v38 = v63[4];
        v68 = v63[5] * 0x98;
        while v68 != 0 {
          v63 = (v38 + 0x80) as *mut i64;
          v64 = (v38 + 0x88) as *mut i64;
          v38 += 0x98;
          v68 -= 0x98;
          if *v64 == *((v16 + 8) as *mut i64) && *v63 == *(v16 as *mut i64) {
            /* kuna: unstructured goto to label_1029c581c */ panic!("kuna: unstructured goto to label_1029c581c");
          }
        }
      }
      else {
        v47 = v63[4];
        v64 = v63[3] as *mut i64;
        if (v63[0x4f] as u64) <= 4 {
          v47 = v63[0x4f];
          v64 = &mut v63[3];
        }
        v38 = v47 * 0x98;
        while v38 != 0 {
          v63 = &mut v64[0x10];
          v60 = &mut v64[0x11];
          v64 = &mut v64[0x13];
          v38 -= 0x98;
          if *v60 == *((v16 + 8) as *mut i64) && *v63 == *(v16 as *mut i64) {
            /* kuna: unstructured goto to label_1029c581c */ panic!("kuna: unstructured goto to label_1029c581c");
          }
        }
      }
    }
// label_1029c56fc:
    __RNvXso_NtCs2EvyNBZUBuT_17delta_collections12cow_hash_mapINtB5_12ChangesSinceNtCs4f27QHmVCtk_11comment_set9CommentIdINtB1e_7CommentNtCse3SEa0eTeop_9selection10DiffAnchorENtNtB7_9allocator12ArcAllocatorENtNtNtNtCs8Mbv00yxnRz_4core4iter6traits8iterator8Iterator4nextCs8IpwkmZUuEM_11thread_view(v18,v22);
    v82 = v44;
  }
  if v22._0_8_ != 0 {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v22._8_8_,v22._0_8_ << 5,8);
    v82 = v45;
  }
  if v92._8_8_ != 0 {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v10._0_8_,v92._8_8_ << 5,8);
    v82 = v46;
  }
  v63 = core::ptr::null_mut__;
  v30 = 0;
  if *(&mut a0[0x44] as *mut u8) == 0xff {
    /* kuna: unstructured goto to label_1029c592c */ panic!("kuna: unstructured goto to label_1029c592c");
  }
// label_1029c58b8:
  __RNvMs6_NtCs3D23YHuNlAj_7deltadb4textINtB5_4TextNtNtB7_5delta7DeltaIdNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE11edits_sinceCs8IpwkmZUuEM_11thread_view(v18,v23,&mut a0[0x4c]);
  __RNvXNtNtCshxvaOLs88l5_5alloc3vec21spec_from_iter_nestedINtB4_3VecINtNtCs3D23YHuNlAj_7deltadb5patch4EditjEEINtB2_18SpecFromIterNestedB11_INtNtNtNtCs8Mbv00yxnRz_4core4iter8adapters10filter_map9FilterMapINtNtNtB2h_7sources7from_fn6FromFnNCNvMs6_NtB16_14fragment_indexINtB3S_13FragmentIndexNtNtB16_5delta7DeltaIdNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorE19visible_edits_since0ENCNvB3O_11edits_since0EE9from_iterCs8IpwkmZUuEM_11thread_view(&mut v24,v18);
  /* kuna: unstructured goto to label_1029c593c */ panic!("kuna: unstructured goto to label_1029c593c");
// label_1029c5c34:
  v33 = core::ptr::null_mut__;
  v32 = 0;
  v54 = *((v83 + 0x10) as *mut i64);
// label_1029c5c2c:
  while v54 == 0 {
    v5 = 1 << ((v2 >> ((v32 & 0x1f) as u64) & 0x1f) as u64);
    if *((v49 + 0x120) as *mut u32) & v5 == 0 {
      /* kuna: unstructured goto to label_1029c5d10 */ panic!("kuna: unstructured goto to label_1029c5d10");
    }
    v5 = *((v49 + 0x120) as *mut u32) & v5 - 1;
    v69 = POPCOUNT((v5 >> 8) as u8);
    v70 = POPCOUNT((v5 >> 0x10) as u8);
    v71 = POPCOUNT((v5 >> 0x18) as u8);
    v49 = *((v49 + CONCAT41(CONCAT13(v71,CONCAT12(v70,CONCAT11(v69,POPCOUNT(v5 as u8)))) >> 8,POPCOUNT(v5 as u8) + v69 + v70 + v71) as u64 * 8 + 0x20) as *mut i64);
    v32 += 5;
    v54 = *((v49 + 0x10) as *mut i64);
  }
  if v54 != 1 { // branch-flip
    v50 = (*((v49 + 0x20) as *mut i64) + 0x4a8) as *mut i64;
    v54 = *((v49 + 0x28) as *mut i64) * 0x4c0;
    loop {
      if v54 == 0 {
        /* kuna: unstructured goto to label_1029c5d10 */ panic!("kuna: unstructured goto to label_1029c5d10");
      }
      v56 = *v50;
      v3 = &mut v50[1];
      v54 -= 0x4c0;
      v50 = &mut v50[0x98];
      if !(*v3 != v37 || v56 != v39) {
        break;
      }
    }
  }
  else {
    v57 = *((v49 + 0x1318) as *mut u64);
    if 5 <= v57 { // branch-flip
      v54 = *((v49 + 0x18) as *mut i64);
      v57 = *((v49 + 0x20) as *mut u64);
    }
    else {
      v54 = v49 + 0x18;
    }
    v50 = (v54 + 0x4a8) as *mut i64;
    v54 = v57 * 0x4c0;
    loop {
      if v54 == 0 {
        /* kuna: unstructured goto to label_1029c5d10 */ panic!("kuna: unstructured goto to label_1029c5d10");
      }
      v56 = *v50;
      v3 = &mut v50[1];
      v54 -= 0x4c0;
      v50 = &mut v50[0x98];
      if !(*v3 != v37 || v56 != v39) {
        break;
      }
    }
  }
  v32 = 0;
  if v33 != core::ptr::null_mut__ {
    v32 = __RNvXs15_Cs4f27QHmVCtk_11comment_setINtB6_7CommentNtCse3SEa0eTeop_9selection10DiffAnchorENtNtCs8Mbv00yxnRz_4core3cmp9PartialEq2eqCs8IpwkmZUuEM_11thread_view(v33,&mut v50[-0x12d]);
  }
// label_1029c5d18:
  v32 ^= 1;
// label_1029c5d1c:
  v39 = 0;
  v33 = &mut v40[2];
  v37 = *v40;
  v58 = v40[1];
  v61 = (v58 ^ (((v37 * 0x517cc1b727220a95) as u64) >> 0x3b | v37 * 0x2f9836e4e44152a0)) * 0x517cc1b727220a95;
  v48 = a0[0x7f];
  v40 = a0[0x7e] as *mut i64;
  v36 = (v61 >> 0x38) as u8;
  v62 = v36 >> 1;
  v53 = v61 & v48;
  v72._0_8_ = *((v40 as i64 + v53) as *mut u64);
  v72._8_8_ = 0;
  v57 = CONCAT17(-((v72._0_8_ >> 0x38) as u8 == v62),CONCAT16(-((v72._0_8_ >> 0x30) as u8 == v62),CONCAT15(-((v72._0_8_ >> 0x28) as u8 == v62),CONCAT14(-((v72._0_8_ >> 0x20) as u8 == v62),CONCAT13(-((v72._0_8_ >> 0x18) as u8 == v62),CONCAT12(-((v72._0_8_ >> 0x10) as u8 == v62),CONCAT11(-((v72._0_8_ >> 8) as u8 == v62),-(v72._0_8_ as u8 == v62)))))))) & 0x8080808080808080;
  loop {
    v26 = v37;
    v88 = v58;
    if v57 == 0 {
// label_1029c5db0:
      if NEON_umaxv(CONCAT17(-(SUB161(v72._0_16_,7) == 0xff),CONCAT16(-(SUB161(v72._0_16_,6) == 0xff),CONCAT15(-(SUB161(v72._0_16_,5) == 0xff),CONCAT14(-(SUB161(v72._0_16_,4) == 0xff),CONCAT13(-(SUB161(v72._0_16_,3) == 0xff),CONCAT12(-(SUB161(v72._0_16_,2) == 0xff),CONCAT11(-(SUB161(v72._0_16_,1) == 0xff),-(SUB161(v72._0_16_,0) == 0xff)))))))),1) & 1 == 0 {
        /* kuna: unstructured goto to label_1029c5dc4 */ panic!("kuna: unstructured goto to label_1029c5dc4");
      }
      if a0[0x80] != 0 { // branch-flip
        v61 = v48 & v61;
        v39 = *((v40 as i64 + v61) as *mut i64);
        v57 = CONCAT17(-(v39 < 0),CONCAT16(-((((v39 as u64) >> 0x30) as u8) < b'\0'),CONCAT15(-((((v39 as u64) >> 0x28) as u8) < b'\0'),CONCAT14(-((((v39 as u64) >> 0x20) as u8) < b'\0'),CONCAT13(-((((v39 as u64) >> 0x18) as u8) < b'\0'),CONCAT12(-((((v39 as u64) >> 0x10) as u8) < b'\0'),CONCAT11(-((((v39 as u64) >> 8) as u8) < b'\0'),-((v39 as u8) < b'\0'))))))));
      }
      else {
        __RINvMs6_NtCs3fRkGY2FHAU_9hashbrown3rawINtB6_8RawTableTNtCs4f27QHmVCtk_11comment_set9CommentIdINtNtCs8Mbv00yxnRz_4core6option6OptionINtNtNtB1y_3ops5range5RangejEEEE14reserve_rehashNCINvNtB8_3map11make_hasherBQ_B1t_INtNtB1y_4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE0ECs8IpwkmZUuEM_11thread_view(&mut a0[0x7e],1,&mut a0[0x82],1);
        v40 = a0[0x7e] as *mut i64;
        v48 = a0[0x7f];
        v61 = v48 & v61;
        v39 = *((v40 as i64 + v61) as *mut i64);
        v57 = CONCAT17(-(v39 < 0),CONCAT16(-((((v39 as u64) >> 0x30) as u8) < b'\0'),CONCAT15(-((((v39 as u64) >> 0x28) as u8) < b'\0'),CONCAT14(-((((v39 as u64) >> 0x20) as u8) < b'\0'),CONCAT13(-((((v39 as u64) >> 0x18) as u8) < b'\0'),CONCAT12(-((((v39 as u64) >> 0x10) as u8) < b'\0'),CONCAT11(-((((v39 as u64) >> 8) as u8) < b'\0'),-((v39 as u8) < b'\0'))))))));
      }
      if v57 == 0 {
        v39 = 8;
        loop {
          v61 = v61 + v39 & v48;
          v54 = *((v40 as i64 + v61) as *mut i64);
          v57 = CONCAT17(-(v54 < 0),CONCAT16(-((((v54 as u64) >> 0x30) as u8) < b'\0'),CONCAT15(-((((v54 as u64) >> 0x28) as u8) < b'\0'),CONCAT14(-((((v54 as u64) >> 0x20) as u8) < b'\0'),CONCAT13(-((((v54 as u64) >> 0x18) as u8) < b'\0'),CONCAT12(-((((v54 as u64) >> 0x10) as u8) < b'\0'),CONCAT11(-((((v54 as u64) >> 8) as u8) < b'\0'),-((v54 as u8) < b'\0'))))))));
          v39 += 8;
          if !(v57 == 0) {
            break;
          }
        }
      }
      v57 = (v57 & 0xaaaaaaaaaaaaaaaa) >> 1 | (v57 & 0x5555555555555555) << 1;
      v57 = (v57 & 0xcccccccccccccccc) >> 2 | (v57 & 0x3333333333333333) << 2;
      v57 = (v57 & 0xf0f0f0f0f0f0f0f0) >> 4 | (v57 & 0xf0f0f0f0f0f0f0f) << 4;
      v57 = (v57 & 0xff00ff00ff00ff00) >> 8 | (v57 & 0xff00ff00ff00ff) << 8;
      v57 = (v57 & 0xffff0000ffff0000) >> 0x10 | (v57 & 0xffff0000ffff) << 0x10;
      v53 = v61 + ((LZCOUNT(v57 >> 0x20 | v57 << 0x20) as u64) >> 3) & v48;
      v57 = *((v40 as i64 + v53) as *mut u8) as u64;
      if b'\0' <= *((v40 as i64 + v53) as *mut u8) {
        v39 = *v40;
        v57 = CONCAT17(-(v39 < 0),CONCAT16(-((((v39 as u64) >> 0x30) as u8) < b'\0'),CONCAT15(-((((v39 as u64) >> 0x28) as u8) < b'\0'),CONCAT14(-((((v39 as u64) >> 0x20) as u8) < b'\0'),CONCAT13(-((((v39 as u64) >> 0x18) as u8) < b'\0'),CONCAT12(-((((v39 as u64) >> 0x10) as u8) < b'\0'),CONCAT11(-((((v39 as u64) >> 8) as u8) < b'\0'),-((v39 as u8) < b'\0'))))))));
        v57 = (v57 & 0xaaaaaaaaaaaaaaaa) >> 1 | (v57 & 0x5555555555555555) << 1;
        v57 = (v57 & 0xcccccccccccccccc) >> 2 | (v57 & 0x3333333333333333) << 2;
        v57 = (v57 & 0xf0f0f0f0f0f0f0f0) >> 4 | (v57 & 0xf0f0f0f0f0f0f0f) << 4;
        v57 = (v57 & 0xff00ff00ff00ff00) >> 8 | (v57 & 0xff00ff00ff00ff) << 8;
        v57 = (v57 & 0xffff0000ffff0000) >> 0x10 | (v57 & 0xffff0000ffff) << 0x10;
        v53 = (LZCOUNT(v57 >> 0x20 | v57 << 0x20) as u64) >> 3;
        v57 = *((v40 as i64 + v53) as *mut u8) as u64;
      }
      *((v40 as i64 + v53) as *mut u8) = v36 >> 1;
      *((v40 as i64 + (v53 - 8 & v48) + 8) as *mut u8) = v36 >> 1;
      v50 = &mut v40[v53 * -5];
      v50[-5] = v37;
      v50[-4] = v58;
      v50[-3] = 0;
      v67._0_8_ = a0[0x80] - (v57 & 1);
      v67._8_8_ = a0[0x81] + 1;
      *(&mut a0[0x80] as *mut [u8; 16]) = v67._0_16_;
      /* kuna: unstructured goto to label_1029c5e5c */ panic!("kuna: unstructured goto to label_1029c5e5c");
    }
// label_1029c5d78:
    v6 = (v57 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v57 >> 7 & 0xff00ff00ff00ff) << 8;
    v6 = (v6 & 0xffff0000ffff0000) >> 0x10 | (v6 & 0xffff0000ffff) << 0x10;
    v50 = &mut v40[(v53 + ((LZCOUNT(v6 >> 0x20 | v6 << 0x20) as u64) >> 3) & v48) * -5];
    if v50[-4] == v58 && v50[-5] == v37 {
      /* kuna: unstructured goto to label_1029c5e5c */ panic!("kuna: unstructured goto to label_1029c5e5c");
    }
    v57 = v57 - 1 & v57;
  }
// label_1029c5d10:
  v32 = (v33 == core::ptr::null_mut__) as u32;
  /* kuna: unstructured goto to label_1029c5d18 */ panic!("kuna: unstructured goto to label_1029c5d18");
// label_1029c5dc4:
  v39 += 8;
  v53 = v53 + v39 & v48;
  v72._0_8_ = *((v40 as i64 + v53) as *mut u64);
  v72._8_8_ = 0;
  v57 = CONCAT17(-((v72._0_8_ >> 0x38) as u8 == v62),CONCAT16(-((v72._0_8_ >> 0x30) as u8 == v62),CONCAT15(-((v72._0_8_ >> 0x28) as u8 == v62),CONCAT14(-((v72._0_8_ >> 0x20) as u8 == v62),CONCAT13(-((v72._0_8_ >> 0x18) as u8 == v62),CONCAT12(-((v72._0_8_ >> 0x10) as u8 == v62),CONCAT11(-((v72._0_8_ >> 8) as u8 == v62),-(v72._0_8_ as u8 == v62)))))))) & 0x8080808080808080;
  if v57 != 0 {
    /* kuna: unstructured goto to label_1029c5d78 */ panic!("kuna: unstructured goto to label_1029c5d78");
  }
  /* kuna: unstructured goto to label_1029c5db0 */ panic!("kuna: unstructured goto to label_1029c5db0");
// label_1029c5e5c:
  v59 = &mut v50[-3] as *mut [u8; 16];
  if v32 & 1 != 0 {
    __RNvMsC_Cs4f27QHmVCtk_11comment_setINtB5_18CommentSetSnapshotNtCse3SEa0eTeop_9selection10DiffAnchorE12comment_spanCs8IpwkmZUuEM_11thread_view(v22,v19,&mut v26);
    /* kuna: unstructured goto to label_1029c5aa4 */ panic!("kuna: unstructured goto to label_1029c5aa4");
  }
  if *(*v59 as *mut i64) != 0 {
    v51 = &mut v84[v85 * 4];
    v57 = v50[-2];
    v39 = v85 * 0x20;
    v55 = v84;
    loop {
      if v39 == 0 {
        if v85 == 0 {
          /* kuna: unstructured goto to label_1029c5ae4 */ panic!("kuna: unstructured goto to label_1029c5ae4");
        }
        v53 = v85 * 0x20 - 0x20;
        if !(v53 as u32) & 0x60 != 0 {
          v39 = -((((v53 as u32) >> 5) + 1) as u64 & 3);
          v52 = v84;
          v48 = v53;
          /* kuna: unstructured goto to label_1029c5f70 */ panic!("kuna: unstructured goto to label_1029c5f70");
        }
        v55 = v84;
        /* kuna: unstructured goto to label_1029c5f90 */ panic!("kuna: unstructured goto to label_1029c5f90");
      }
      v52 = &mut v55[4];
      v53 = *v55;
      v4 = &mut v55[1];
      v39 -= 0x20;
      v55 = v52;
      if !((v50[-1] as u64) < v53 || *v4 < v57) {
        break;
      }
    }
    v18._0_16_ = *v66;
    v94 = v60[-v31 as i64 * 0x13 + -0x11];
    v95 = v60[-v31 as i64 * 0x13 + -0x10];
    v28 = v60[-v31 as i64 * 0x13 + -0xf] as *mut i64;
    v96 = v60[-v31 as i64 * 0x13 + -0xe];
    v97 = v60[-v31 as i64 * 0x13 + -0xd] as *mut i64;
    v98 = v60[-v31 as i64 * 0x13 + -0xc];
    v99._0_16_ = *(&mut v60[-v31 as i64 * 0x13 + -0xb] as *mut [u8; 16]);
    v100._0_16_ = *(&mut v60[-v31 as i64 * 0x13 + -9] as *mut [u8; 16]);
    v101._0_16_ = *(&mut v60[-v31 as i64 * 0x13 + -7] as *mut [u8; 16]);
    v102._0_16_ = *(&mut v60[-v31 as i64 * 0x13 + -5] as *mut [u8; 16]);
    __RNvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB5_7HashMapNtNtCs3D23YHuNlAj_7deltadb13buffer_anchor12BufferAnchoruINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE6insertCs8IpwkmZUuEM_11thread_view(&mut v25,v18);
    __RNvMsC_Cs4f27QHmVCtk_11comment_setINtB5_18CommentSetSnapshotNtCse3SEa0eTeop_9selection10DiffAnchorE12comment_spanCs8IpwkmZUuEM_11thread_view(v18,v19,&mut v26);
    v50[-1] = v94;
    *v59 = v18._0_16_;
    /* kuna: unstructured goto to label_1029c5ae4 */ panic!("kuna: unstructured goto to label_1029c5ae4");
  }
  __RNvMsC_Cs4f27QHmVCtk_11comment_setINtB5_18CommentSetSnapshotNtCse3SEa0eTeop_9selection10DiffAnchorE12comment_spanCs8IpwkmZUuEM_11thread_view(v22,v19,&mut v26);
  if *(*v59 as *mut u32) & 1 != 0 { // branch-flip
    if ((v22._0_4_ & 1 == 0 || (v50[-2] != v22._8_8_)) || (v50[-1] != v92._0_8_)) {
// label_1029c5aa4:
      v18._0_16_ = *v66;
      v94 = v60[-v31 as i64 * 0x13 + -0x11];
      v95 = v60[-v31 as i64 * 0x13 + -0x10];
      v28 = v60[-v31 as i64 * 0x13 + -0xf] as *mut i64;
      v96 = v60[-v31 as i64 * 0x13 + -0xe];
      v97 = v60[-v31 as i64 * 0x13 + -0xd] as *mut i64;
      v98 = v60[-v31 as i64 * 0x13 + -0xc];
      v99._0_16_ = *(&mut v60[-v31 as i64 * 0x13 + -0xb] as *mut [u8; 16]);
      v100._0_16_ = *(&mut v60[-v31 as i64 * 0x13 + -9] as *mut [u8; 16]);
      v101._0_16_ = *(&mut v60[-v31 as i64 * 0x13 + -7] as *mut [u8; 16]);
      v102._0_16_ = *(&mut v60[-v31 as i64 * 0x13 + -5] as *mut [u8; 16]);
      __RNvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB5_7HashMapNtNtCs3D23YHuNlAj_7deltadb13buffer_anchor12BufferAnchoruINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE6insertCs8IpwkmZUuEM_11thread_view(&mut v25,v18);
    }
  }
  else if v22._0_4_ & 1 != 0 {
    /* kuna: unstructured goto to label_1029c5aa4 */ panic!("kuna: unstructured goto to label_1029c5aa4");
  }
  v50[-1] = v92._0_8_;
  *v59 = v22._0_16_;
// label_1029c5ae4:
  v40 = v33;
  if v33 == &mut v65[v34 * 2] {
    /* kuna: unstructured goto to label_1029c5984 */ panic!("kuna: unstructured goto to label_1029c5984");
  }
  /* kuna: unstructured goto to label_1029c5af0 */ panic!("kuna: unstructured goto to label_1029c5af0");
  loop {
    v48 -= 0x20;
    v29 = v39 == -1;
    v39 += 1;
    v52 = v55;
    if v29 {
      break;
    }
// label_1029c5f70:
    v55 = &mut v52[4];
    v61 = v52[1];
    if v61 < v57 {
      if v48 == 0 {
        /* kuna: unstructured goto to label_1029c6078 */ panic!("kuna: unstructured goto to label_1029c6078");
      }
      /* kuna: unstructured goto to label_1029c6044 */ panic!("kuna: unstructured goto to label_1029c6044");
    }
  }
// label_1029c5f90:
  v52 = v55;
  if 0x60 <= v53 {
    loop {
      v61 = v52[1];
      if v61 < v57 {
        v55 = &mut v52[4];
// label_1029c6004:
        if v55 != v51 {
// label_1029c6044:
          v53 = ((v51 as i64 - v55 as i64) as u64) >> 5;
          v51 = v52;
          loop {
            v58 = v55[1];
            v48 = v61;
            v52 = v51;
            if v61 <= v58 {
              v48 = v58;
              v52 = v55;
            }
            if v57 <= v58 {
              v52 = v51;
              v48 = v61;
            }
            v61 = v48;
            v55 = &mut v55[4];
            v53 -= 1;
            v51 = v52;
            if !(v53 != 0) {
              break;
            }
          }
          v61 = v52[1];
        }
// label_1029c6078:
        v39 = (v57 - v61) + v52[3];
        v50[-2] = v39;
        v50[-1] = (v50[-1] - v57) + v39;
        /* kuna: unstructured goto to label_1029c5ae4 */ panic!("kuna: unstructured goto to label_1029c5ae4");
      }
      v61 = v52[5];
      if v61 < v57 {
        v55 = &mut v52[8];
        v52 = &mut v52[4];
        /* kuna: unstructured goto to label_1029c6004 */ panic!("kuna: unstructured goto to label_1029c6004");
      }
      v61 = v52[9];
      if v61 < v57 {
        v55 = &mut v52[0xc];
        v52 = &mut v52[8];
        /* kuna: unstructured goto to label_1029c6004 */ panic!("kuna: unstructured goto to label_1029c6004");
      }
      v55 = &mut v52[0x10];
      v61 = v52[0xd];
      if v61 < v57 {
        v52 = &mut v52[0xc];
        /* kuna: unstructured goto to label_1029c6004 */ panic!("kuna: unstructured goto to label_1029c6004");
      }
      v52 = v55;
      if !(v55 != v51) {
        break;
      }
    }
  }
  /* kuna: unstructured goto to label_1029c5ae4 */ panic!("kuna: unstructured goto to label_1029c5ae4");
// label_1029c61e8:
  v98 = v63 as i64 + v82 + 1;
  v38 = *v63;
  v97 = &mut v63[1];
  v22._8_8_ = v68;
  v22._0_8_ = v64 as u64;
  v96 = CONCAT17(-(0 <= v38),CONCAT16(-(b'\0' <= (((v38 as u64) >> 0x30) as u8)),CONCAT15(-(b'\0' <= (((v38 as u64) >> 0x28) as u8)),CONCAT14(-(b'\0' <= (((v38 as u64) >> 0x20) as u8)),CONCAT13(-(b'\0' <= (((v38 as u64) >> 0x18) as u8)),CONCAT12(-(b'\0' <= (((v38 as u64) >> 0x10) as u8)),CONCAT11(-(b'\0' <= (((v38 as u64) >> 8) as u8)),-(b'\0' <= (v38 as u8))))))))) & 0x8080808080808080;
  v13._8_8_ = 0;
  v13._0_8_ = v18._8_8_;
  v18._0_16_ = v13._0_16_ << 0x40;
  v94 = 0;
  v99._0_8_ = a1;
  v92._0_16_ = v7._0_16_;
  v28 = v63;
  __RINvXs_NtNtNtCs8Mbv00yxnRz_4core4iter8adapters6copiedINtB5_6CopiedINtNtB7_7flatten7FlattenINtNtNtNtCs82bWklYMk3w_3std11collections4hash3map6ValuesNtNtCs3D23YHuNlAj_7deltadb13buffer_anchor12BufferAnchorINtNtCshxvaOLs88l5_5alloc3vec3VecNtCs4f27QHmVCtk_11comment_set9CommentIdEEEENtNtNtB9_6traits8iterator8Iterator4folduNCINvNtB7_3map8map_foldB3K_TB3K_uEuNCINvXs8_NtCs3fRkGY2FHAU_9hashbrown3setINtB5N_7HashSetB3K_INtNtBb_4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEEINtNtB4v_7collect6ExtendB3K_E6extendBP_E0NCINvNvB4r_8for_each4callB5w_NCINvXs1i_NtB5P_3mapINtB8X_7HashMapB3K_uB6A_EIB7G_B5w_E6extendINtB5a_3MapBP_B5E_EE0E0E0ECs8IpwkmZUuEM_11thread_view(v18,v22);
  v16 = v22._0_8_;
  v17 = v22._8_8_;
  v38 = a0[0x81];
  if v38 != 0 {
    v60 = a0[0x7e] as *mut i64;
    v63 = &mut v60[1];
    v68 = *v60;
    v47 = CONCAT17(-(0 <= v68),CONCAT16(-(b'\0' <= (((v68 as u64) >> 0x30) as u8)),CONCAT15(-(b'\0' <= (((v68 as u64) >> 0x28) as u8)),CONCAT14(-(b'\0' <= (((v68 as u64) >> 0x20) as u8)),CONCAT13(-(b'\0' <= (((v68 as u64) >> 0x18) as u8)),CONCAT12(-(b'\0' <= (((v68 as u64) >> 0x10) as u8)),CONCAT11(-(b'\0' <= (((v68 as u64) >> 8) as u8)),-(b'\0' <= (v68 as u8))))))))) & 0x8080808080808080;
    v57 = a0[0x7f];
    v68 = a0[0x80];
    v64 = v60; // branch-flip
    v34 = v38;
    if v92._8_8_ != 0 {
      loop {
        while v47 == 0 {
          v41 = &mut v63[1];
          v39 = *v63;
          v64 = &mut v64[-0x28];
          v47 = CONCAT17(-(0 <= v39),CONCAT16(-(b'\0' <= (((v39 as u64) >> 0x30) as u8)),CONCAT15(-(b'\0' <= (((v39 as u64) >> 0x28) as u8)),CONCAT14(-(b'\0' <= (((v39 as u64) >> 0x20) as u8)),CONCAT13(-(b'\0' <= (((v39 as u64) >> 0x18) as u8)),CONCAT12(-(b'\0' <= (((v39 as u64) >> 0x10) as u8)),CONCAT11(-(b'\0' <= (((v39 as u64) >> 8) as u8)),-(b'\0' <= (v39 as u8))))))))) & 0x8080808080808080;
          v63 = v41;
        }
        v39 = 0;
        v53 = (v47 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v47 >> 7 & 0xff00ff00ff00ff) << 8;
        v53 = (v53 & 0xffff0000ffff0000) >> 0x10 | (v53 & 0xffff0000ffff) << 0x10;
        v47 = v47 - 1 & v47;
        v41 = &mut v64[-(((LZCOUNT(v53 >> 0x20 | v53 << 0x20) as u64) >> 3) as i32) as i64 * 5];
        v53 = (v41[-4] ^ (((v41[-5] * 0x517cc1b727220a95) as u64) >> 0x3b | v41[-5] * 0x2f9836e4e44152a0)) * 0x517cc1b727220a95;
        v36 = (v53 >> 0x39) as u8;
        v34 -= 1;
        loop {
          v53 &= v22._8_8_;
          v74 = *((v22._0_8_ + v53) as *mut u64);
          v62 = ((v74 as u64) >> 8) as u8;
          v75 = ((v74 as u64) >> 0x10) as u8;
          v76 = ((v74 as u64) >> 0x18) as u8;
          v77 = ((v74 as u64) >> 0x20) as u8;
          v78 = ((v74 as u64) >> 0x28) as u8;
          v79 = ((v74 as u64) >> 0x30) as u8;
          v80 = ((v74 as u64) >> 0x38) as u8;
          v48 = CONCAT17(-(v80 == v36),CONCAT16(-(v79 == v36),CONCAT15(-(v78 == v36),CONCAT14(-(v77 == v36),CONCAT13(-(v76 == v36),CONCAT12(-(v75 == v36),CONCAT11(-(v62 == v36),-(v74 as u8 == v36)))))))) & 0x8080808080808080;
          if v48 != 0 {
            loop {
              v61 = (v48 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v48 >> 7 & 0xff00ff00ff00ff) << 8;
              v61 = (v61 & 0xffff0000ffff0000) >> 0x10 | (v61 & 0xffff0000ffff) << 0x10;
              v37 = v22._0_8_ + (v53 + ((LZCOUNT(v61 >> 0x20 | v61 << 0x20) as u64) >> 3) & v22._8_8_) * -0x10;
              if v41[-4] == *((v37 + -8) as *mut i64) && v41[-5] == *((v37 + -0x10) as *mut i64) {
                /* kuna: unstructured goto to label_1029c6374 */ panic!("kuna: unstructured goto to label_1029c6374");
              }
              v48 = v48 - 1 & v48;
              if !(v48 != 0) {
                break;
              }
            }
          }
          if NEON_umaxv(CONCAT17(-(v80 == 0xff),CONCAT16(-(v79 == 0xff),CONCAT15(-(v78 == 0xff),CONCAT14(-(v77 == 0xff),CONCAT13(-(v76 == 0xff),CONCAT12(-(v75 == 0xff),CONCAT11(-(v62 == 0xff),-(v74 as u8 == 0xff)))))))),1) & 1 != 0 {
            break;
          }
          v39 += 8;
          v53 += v39;
        }
        v39 = (v60 as i64 - v41 as i64 >> 3) * -0x3333333333333333;
        v1 = (v60 as i64 + (v57 & v39 - 8)) as *mut u64;
        v74 = *v1;
        v73 = *((v60 as i64 + v39) as *mut u64);
        v53 = CONCAT17(-(((v73 as u64) >> 0x38) as u8 == 0xff),CONCAT16(-(((v73 as u64) >> 0x30) as u8 == 0xff),CONCAT15(-(((v73 as u64) >> 0x28) as u8 == 0xff),CONCAT14(-(((v73 as u64) >> 0x20) as u8 == 0xff),CONCAT13(-(((v73 as u64) >> 0x18) as u8 == 0xff),CONCAT12(-(((v73 as u64) >> 0x10) as u8 == 0xff),CONCAT11(-(((v73 as u64) >> 8) as u8 == 0xff),-(v73 as u8 == 0xff))))))));
        v53 = (v53 & 0xaaaaaaaaaaaaaaaa) >> 1 | (v53 & 0x5555555555555555) << 1;
        v53 = (v53 & 0xcccccccccccccccc) >> 2 | (v53 & 0x3333333333333333) << 2;
        v53 = (v53 & 0xf0f0f0f0f0f0f0f0) >> 4 | (v53 & 0xf0f0f0f0f0f0f0f) << 4;
        v53 = (v53 & 0xff00ff00ff00ff00) >> 8 | (v53 & 0xff00ff00ff00ff) << 8;
        v53 = (v53 & 0xffff0000ffff0000) >> 0x10 | (v53 & 0xffff0000ffff) << 0x10;
        if 8 <= ((LZCOUNT(v53 >> 0x20 | v53 << 0x20) as u64) >> 3) + ((LZCOUNT(CONCAT17(-(((v74 as u64) >> 0x38) as u8 == 0xff),CONCAT16(-(((v74 as u64) >> 0x30) as u8 == 0xff),CONCAT15(-(((v74 as u64) >> 0x28) as u8 == 0xff),CONCAT14(-(((v74 as u64) >> 0x20) as u8 == 0xff),CONCAT13(-(((v74 as u64) >> 0x18) as u8 == 0xff),CONCAT12(-(((v74 as u64) >> 0x10) as u8 == 0xff),CONCAT11(-(((v74 as u64) >> 8) as u8 == 0xff),-(v74 as u8 == 0xff))))))))) as u64) >> 3) { // branch-flip
          v35 = 0x80;
        }
        else {
          v68 += 1;
          a0[0x80] = v68;
          v35 = 0xff;
        }
        *((v60 as i64 + v39) as *mut u8) = v35;
        *(&mut v1[1] as *mut u8) = v35;
        v38 -= 1;
        a0[0x81] = v38;
// label_1029c6374:
        if !(v34 != 0) {
          break;
        }
      }
    }
    else {
      loop {
        while v47 == 0 {
          v41 = &mut v63[1];
          v34 = *v63;
          v64 = &mut v64[-0x28];
          v47 = CONCAT17(-(0 <= v34),CONCAT16(-(b'\0' <= (((v34 as u64) >> 0x30) as u8)),CONCAT15(-(b'\0' <= (((v34 as u64) >> 0x28) as u8)),CONCAT14(-(b'\0' <= (((v34 as u64) >> 0x20) as u8)),CONCAT13(-(b'\0' <= (((v34 as u64) >> 0x18) as u8)),CONCAT12(-(b'\0' <= (((v34 as u64) >> 0x10) as u8)),CONCAT11(-(b'\0' <= (((v34 as u64) >> 8) as u8)),-(b'\0' <= (v34 as u8))))))))) & 0x8080808080808080;
          v63 = v41;
        }
        v53 = (v47 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v47 >> 7 & 0xff00ff00ff00ff) << 8;
        v53 = (v53 & 0xffff0000ffff0000) >> 0x10 | (v53 & 0xffff0000ffff) << 0x10;
        v34 = (v60 as i64 - &mut v64[-(((LZCOUNT(v53 >> 0x20 | v53 << 0x20) as u64) >> 3) as i32) as i64 * 5] as i64 >> 3) * -0x3333333333333333;
        v1 = (v60 as i64 + (v34 - 8 & v57)) as *mut u64;
        v74 = *v1;
        v73 = *((v60 as i64 + v34) as *mut u64);
        v53 = CONCAT17(-(((v73 as u64) >> 0x38) as u8 == 0xff),CONCAT16(-(((v73 as u64) >> 0x30) as u8 == 0xff),CONCAT15(-(((v73 as u64) >> 0x28) as u8 == 0xff),CONCAT14(-(((v73 as u64) >> 0x20) as u8 == 0xff),CONCAT13(-(((v73 as u64) >> 0x18) as u8 == 0xff),CONCAT12(-(((v73 as u64) >> 0x10) as u8 == 0xff),CONCAT11(-(((v73 as u64) >> 8) as u8 == 0xff),-(v73 as u8 == 0xff))))))));
        v53 = (v53 & 0xaaaaaaaaaaaaaaaa) >> 1 | (v53 & 0x5555555555555555) << 1;
        v53 = (v53 & 0xcccccccccccccccc) >> 2 | (v53 & 0x3333333333333333) << 2;
        v53 = (v53 & 0xf0f0f0f0f0f0f0f0) >> 4 | (v53 & 0xf0f0f0f0f0f0f0f) << 4;
        v53 = (v53 & 0xff00ff00ff00ff00) >> 8 | (v53 & 0xff00ff00ff00ff) << 8;
        v53 = (v53 & 0xffff0000ffff0000) >> 0x10 | (v53 & 0xffff0000ffff) << 0x10;
        if 8 <= ((LZCOUNT(v53 >> 0x20 | v53 << 0x20) as u64) >> 3) + ((LZCOUNT(CONCAT17(-(((v74 as u64) >> 0x38) as u8 == 0xff),CONCAT16(-(((v74 as u64) >> 0x30) as u8 == 0xff),CONCAT15(-(((v74 as u64) >> 0x28) as u8 == 0xff),CONCAT14(-(((v74 as u64) >> 0x20) as u8 == 0xff),CONCAT13(-(((v74 as u64) >> 0x18) as u8 == 0xff),CONCAT12(-(((v74 as u64) >> 0x10) as u8 == 0xff),CONCAT11(-(((v74 as u64) >> 8) as u8 == 0xff),-(v74 as u8 == 0xff))))))))) as u64) >> 3) { // branch-flip
          v35 = 0x80;
        }
        else {
          v68 += 1;
          a0[0x80] = v68;
          v35 = 0xff;
        }
        v47 = v47 - 1 & v47;
        *((v60 as i64 + v34) as *mut u8) = v35;
        v38 -= 1;
        *(&mut v1[1] as *mut u8) = v35;
        a0[0x81] = v38;
        if !(v38 != 0) {
          break;
        }
      }
    }
  }
  __RNvXsg_NtCs3fRkGY2FHAU_9hashbrown3rawINtB5_8RawTableTNtNtCs3D23YHuNlAj_7deltadb13buffer_anchor12BufferAnchorINtNtCshxvaOLs88l5_5alloc3vec3VecNtCs4f27QHmVCtk_11comment_set9CommentIdEEENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCs8IpwkmZUuEM_11thread_view(&mut a0[0x7a]);
  v8._8_8_ = v89;
  v8._0_8_ = v27 as u64;
  v9._8_8_ = v91;
  v9._0_8_ = v90;
  *(&mut a0[0x7a] as *mut [u8; 16]) = v8._0_16_;
  *(&mut a0[0x7c] as *mut [u8; 16]) = v9._0_16_;
  if (v17 != 0 && (v38 = v17 * 0x11 + 0x19, v38 != 0)) {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v16 + v17 * -0x10 + -0x10,v38,8);
  }
  /* kuna: unstructured goto to label_1029c64cc */ panic!("kuna: unstructured goto to label_1029c64cc");
// label_1029c581c:
  if v22._0_8_ != 0 {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v22._8_8_,v22._0_8_ << 5,8);
  }
  if v92._8_8_ != 0 {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v10._0_8_,v92._8_8_ << 5,8);
  }
// label_1029c5850:
  __RNvMsF_Csd3o7nXBhynO_6threadNtB5_6Thread26refresh_delivered_comments(a1,a0);
  if *a0 != -1 { // branch-flip
    v38 = a0[1];
    v68 = a0[2];
    v34 = v38 + v68 * 0x98;
    v18._8_8_ = dat_1096526a0;
    v18._0_8_ = dat_109652698 as i64;
    v94 = dat_1096526a8;
    v95 = dat_1096526b0;
    if v68 != 0 {
      /* kuna: unstructured goto to label_1029c66f0 */ panic!("kuna: unstructured goto to label_1029c66f0");
    }
  }
  else {
    v7._0_16_ = __RNvNtCs8Mbv00yxnRz_4core6option13expect_failed(0x107e52afd,0x26,0x109652dc8);
    v34 = SUB168(v7._0_16_,8);
    v38 = SUB168(v7._0_16_,0);
    v68 = v42;
// label_1029c66f0:
    __RINvMs6_NtCs3fRkGY2FHAU_9hashbrown3rawINtB6_8RawTableTNtNtCs3D23YHuNlAj_7deltadb13buffer_anchor12BufferAnchorINtNtCshxvaOLs88l5_5alloc3vec3VecBQ_EEE14reserve_rehashNCINvNtB8_3map11make_hasherBQ_B1J_INtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE0ECsd3o7nXBhynO_6thread(v18,v68,&mut v28,1);
  }
  __RINvXs0_NtNtNtCs8Mbv00yxnRz_4core4iter8adapters3mapINtB6_3MapIBO_INtNtNtBc_5slice4iter4IterTNtNtCs3D23YHuNlAj_7deltadb13buffer_anchor12BufferAnchorINtNtCshxvaOLs88l5_5alloc3vec3VecNtCs4f27QHmVCtk_11comment_set9CommentIdEEENCNvMsH_Csd3o7nXBhynO_6threadNtB3G_17DeliveredComments20deliveries_by_anchor0ENCNCNvMs0_NtCs8IpwkmZUuEM_11thread_view17user_message_railNtB4Y_14MarkerComments7refreshs3_00ENtNtNtBa_6traits8iterator8Iterator4folduNCINvNvB6k_8for_each4callB1r_NCINvXs1i_NtCs3fRkGY2FHAU_9hashbrown3mapINtB7B_7HashMapB1s_B2l_INtNtBc_4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEEINtNtB6o_7collect6ExtendB1r_E6extendBN_E0E0EB50_(v38,v34,v18);
  v30 = 1;
  v81 = v94;
  v82 = v18._8_8_;
  v63 = v18._0_8_ as *mut i64;
  a1 = v95;
  if *(&mut a0[0x44] as *mut u8) != 0xff {
    /* kuna: unstructured goto to label_1029c58b8 */ panic!("kuna: unstructured goto to label_1029c58b8");
  }
// label_1029c592c:
  v24 = 0;
  v84 = 0x8 as *mut u64;
  v85 = 0;
// label_1029c593c:
  v68 = dat_1096526a0;
  v64 = dat_109652698;
  v7._8_8_ = dat_1096526b0;
  v7._0_8_ = dat_1096526a8;
  v25 = dat_109652698;
  v86 = dat_1096526a0;
  v38 = a0[0x7d];
  if v63 != core::ptr::null_mut__ {
    v38 = a1;
  }
  v87._0_16_ = v7._0_16_;
  if v38 != 0 {
    v60 = a0[0x7a] as *mut i64;
    if v63 != core::ptr::null_mut__ {
      v60 = v63;
    }
    v41 = &mut v60[1];
    v34 = *v60;
    v47 = CONCAT17(-(0 <= v34),CONCAT16(-(b'\0' <= (((v34 as u64) >> 0x30) as u8)),CONCAT15(-(b'\0' <= (((v34 as u64) >> 0x28) as u8)),CONCAT14(-(b'\0' <= (((v34 as u64) >> 0x20) as u8)),CONCAT13(-(b'\0' <= (((v34 as u64) >> 0x18) as u8)),CONCAT12(-(b'\0' <= (((v34 as u64) >> 0x10) as u8)),CONCAT11(-(b'\0' <= (((v34 as u64) >> 8) as u8)),-(b'\0' <= (v34 as u8))))))))) & 0x8080808080808080;
    loop {
      while v47 == 0 {
        v40 = &mut v41[1];
        v34 = *v41;
        v60 = &mut v60[-0x98];
        v47 = CONCAT17(-(0 <= v34),CONCAT16(-(b'\0' <= (((v34 as u64) >> 0x30) as u8)),CONCAT15(-(b'\0' <= (((v34 as u64) >> 0x28) as u8)),CONCAT14(-(b'\0' <= (((v34 as u64) >> 0x20) as u8)),CONCAT13(-(b'\0' <= (((v34 as u64) >> 0x18) as u8)),CONCAT12(-(b'\0' <= (((v34 as u64) >> 0x10) as u8)),CONCAT11(-(b'\0' <= (((v34 as u64) >> 8) as u8)),-(b'\0' <= (v34 as u8))))))))) & 0x8080808080808080;
        v41 = v40;
      }
      v57 = (v47 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v47 >> 7 & 0xff00ff00ff00ff) << 8;
      v57 = (v57 & 0xffff0000ffff0000) >> 0x10 | (v57 & 0xffff0000ffff) << 0x10;
      v31 = ((LZCOUNT(v57 >> 0x20 | v57 << 0x20) as u64) >> 3) as i32;
      v66 = &mut v60[-v31 as i64 * 0x13 + -0x13] as *mut [u8; 16];
      if v30 {
        if a0[0x7d] != 0 {
          v11._8_8_ = 0;
          v11._0_8_ = v18._8_8_;
          v18._0_16_ = v11._0_16_ << 0x40;
          __RINvXs8_NtCs3D23YHuNlAj_7deltadb13buffer_anchorNtB6_12BufferAnchorNtNtCs8Mbv00yxnRz_4core4hash4Hash4hashNtCs8e1SvAfws52_6fxhash8FxHasherECs8IpwkmZUuEM_11thread_view(&mut v60[-v31 as i64 * 0x13 + -0x13],v18);
          v34 = __RINvMs6_NtCs3fRkGY2FHAU_9hashbrown3rawINtB6_8RawTableTNtNtCs3D23YHuNlAj_7deltadb13buffer_anchor12BufferAnchorINtNtCshxvaOLs88l5_5alloc3vec3VecNtCs4f27QHmVCtk_11comment_set9CommentIdEEE4findNCINvNtB8_3map14equivalent_keyBQ_BQ_B1J_E0ECs8IpwkmZUuEM_11thread_view(&mut a0[0x7a],v18._0_8_,&mut v60[-v31 as i64 * 0x13 + -0x13]);
          if (v34 != 0 && (v39 = *((v34 + -8) as *mut i64), v39 == v60[-v31 as i64 * 0x13 + -1])) {
            if v39 != 0 {
              v40 = v60[-v31 as i64 * 0x13 + -2] as *mut i64;
              v65 = *((v34 + -0x10) as *mut *mut i64);
              loop {
                v50 = &mut v65[2];
                v33 = &mut v40[2];
                if v65[1] != v40[1] || *v65 != *v40 {
                  /* kuna: unstructured goto to label_1029c5a4c */ panic!("kuna: unstructured goto to label_1029c5a4c");
                }
                v39 -= 1;
                v40 = v33;
                v65 = v50;
                if !(v39 != 0) {
                  break;
                }
              }
            }
            /* kuna: unstructured goto to label_1029c5a7c */ panic!("kuna: unstructured goto to label_1029c5a7c");
          }
        }
// label_1029c5a4c:
        v18._0_16_ = *v66;
        v94 = v60[-v31 as i64 * 0x13 + -0x11];
        v95 = v60[-v31 as i64 * 0x13 + -0x10];
        v28 = v60[-v31 as i64 * 0x13 + -0xf] as *mut i64;
        v96 = v60[-v31 as i64 * 0x13 + -0xe];
        v97 = v60[-v31 as i64 * 0x13 + -0xd] as *mut i64;
        v98 = v60[-v31 as i64 * 0x13 + -0xc];
        v99._0_16_ = *(&mut v60[-v31 as i64 * 0x13 + -0xb] as *mut [u8; 16]);
        v100._0_16_ = *(&mut v60[-v31 as i64 * 0x13 + -9] as *mut [u8; 16]);
        v101._0_16_ = *(&mut v60[-v31 as i64 * 0x13 + -7] as *mut [u8; 16]);
        v102._0_16_ = *(&mut v60[-v31 as i64 * 0x13 + -5] as *mut [u8; 16]);
        __RNvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB5_7HashMapNtNtCs3D23YHuNlAj_7deltadb13buffer_anchor12BufferAnchoruINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE6insertCs8IpwkmZUuEM_11thread_view(&mut v25,v18);
      }
// label_1029c5a7c:
      v34 = v60[-v31 as i64 * 0x13 + -1];
      if v34 != 0 {
        v65 = v60[-v31 as i64 * 0x13 + -2] as *mut i64;
        v40 = v65;
// label_1029c5af0:
        if !v30 {
          v32 = 0;
          /* kuna: unstructured goto to label_1029c5d1c */ panic!("kuna: unstructured goto to label_1029c5d1c");
        }
        if *(&mut a0[0x44] as *mut u8) == 0xff {
          v32 = 1;
          /* kuna: unstructured goto to label_1029c5d1c */ panic!("kuna: unstructured goto to label_1029c5d1c");
        }
        v32 = 0;
        v39 = *v40;
        v37 = v40[1];
        v2 = ((v39 as u64) >> 0x20) as u32 ^ (((v39 as i32 * 0x27220a95) as u32) >> 0x1b | v39 as i32 * -0x1bbead60);
        v2 = v37 as u32 ^ (v2 * 0x27220a95 >> 0x1b | v2 * -0x1bbead60);
        v2 = (((v37 as u64) >> 0x20) as u32 ^ (v2 * 0x27220a95 >> 0x1b | v2 * -0x1bbead60)) * 0x27220a95;
        v54 = a0[0x76];
        v56 = *((v54 + 0x10) as *mut i64);
        while  {
          v49 = v83;
          v56 == 0
        } {
          v5 = 1 << ((v2 >> ((v32 & 0x1f) as u64) & 0x1f) as u64);
          if *((v54 + 0x120) as *mut u32) & v5 == 0 {
            /* kuna: unstructured goto to label_1029c5c34 */ panic!("kuna: unstructured goto to label_1029c5c34");
          }
          v5 = *((v54 + 0x120) as *mut u32) & v5 - 1;
          v69 = POPCOUNT((v5 >> 8) as u8);
          v70 = POPCOUNT((v5 >> 0x10) as u8);
          v71 = POPCOUNT((v5 >> 0x18) as u8);
          v32 += 5;
          v54 = *((v54 + CONCAT41(CONCAT13(v71,CONCAT12(v70,CONCAT11(v69,POPCOUNT(v5 as u8)))) >> 8,POPCOUNT(v5 as u8) + v69 + v70 + v71) as u64 * 8 + 0x20) as *mut i64);
          v56 = *((v54 + 0x10) as *mut i64);
        }
        if v56 != 1 { // branch-flip
          v33 = (*((v54 + 0x20) as *mut i64) + 0x4a8) as *mut i64;
          v54 = *((v54 + 0x28) as *mut i64) * 0x4c0;
          loop {
            if v54 == 0 {
              /* kuna: unstructured goto to label_1029c5c34 */ panic!("kuna: unstructured goto to label_1029c5c34");
            }
            v56 = *v33;
            v50 = &mut v33[1];
            v54 -= 0x4c0;
            v33 = &mut v33[0x98];
            if !(*v50 != v37 || v56 != v39) {
              break;
            }
          }
        }
        else {
          v57 = *((v54 + 0x1318) as *mut u64);
          if 5 <= v57 { // branch-flip
            v56 = *((v54 + 0x18) as *mut i64);
            v57 = *((v54 + 0x20) as *mut u64);
          }
          else {
            v56 = v54 + 0x18;
          }
          v33 = (v56 + 0x4a8) as *mut i64;
          v54 = v57 * 0x4c0;
          loop {
            if v54 == 0 {
              /* kuna: unstructured goto to label_1029c5c34 */ panic!("kuna: unstructured goto to label_1029c5c34");
            }
            v56 = *v33;
            v50 = &mut v33[1];
            v54 -= 0x4c0;
            v33 = &mut v33[0x98];
            if !(*v50 != v37 || v56 != v39) {
              break;
            }
          }
        }
        v33 = &mut v33[-0x12d];
        v32 = 0;
        v54 = *((v83 + 0x10) as *mut i64);
        /* kuna: unstructured goto to label_1029c5c2c */ panic!("kuna: unstructured goto to label_1029c5c2c");
      }
// label_1029c5984:
      v47 = v47 - 1 & v47;
      v38 -= 1;
      if !(v38 != 0) {
        break;
      }
    }
  }
  if v63 != core::ptr::null_mut__ {
    v89 = v82;
    v60 = a0[0x7a] as *mut i64;
    v41 = &mut v60[1];
    v38 = *v60;
    v90 = v81;
    v47 = CONCAT17(-(0 <= v38),CONCAT16(-(b'\0' <= (((v38 as u64) >> 0x30) as u8)),CONCAT15(-(b'\0' <= (((v38 as u64) >> 0x28) as u8)),CONCAT14(-(b'\0' <= (((v38 as u64) >> 0x20) as u8)),CONCAT13(-(b'\0' <= (((v38 as u64) >> 0x18) as u8)),CONCAT12(-(b'\0' <= (((v38 as u64) >> 0x10) as u8)),CONCAT11(-(b'\0' <= (((v38 as u64) >> 8) as u8)),-(b'\0' <= (v38 as u8))))))))) & 0x8080808080808080;
    v38 = a0[0x7d];
    v27 = v63;
    v91 = a1;
    loop {
      if v47 == 0 {
        v40 = v41;
        if v38 == 0 {
          /* kuna: unstructured goto to label_1029c61e8 */ panic!("kuna: unstructured goto to label_1029c61e8");
        }
        loop {
          v41 = &mut v40[1];
          v34 = *v40;
          v60 = &mut v60[-0x98];
          v47 = CONCAT17(-(0 <= v34),CONCAT16(-(b'\0' <= (((v34 as u64) >> 0x30) as u8)),CONCAT15(-(b'\0' <= (((v34 as u64) >> 0x28) as u8)),CONCAT14(-(b'\0' <= (((v34 as u64) >> 0x20) as u8)),CONCAT13(-(b'\0' <= (((v34 as u64) >> 0x18) as u8)),CONCAT12(-(b'\0' <= (((v34 as u64) >> 0x10) as u8)),CONCAT11(-(b'\0' <= (((v34 as u64) >> 8) as u8)),-(b'\0' <= (v34 as u8))))))))) & 0x8080808080808080;
          v40 = v41;
          if !(v47 == 0) {
            break;
          }
        }
      }
      v57 = (v47 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v47 >> 7 & 0xff00ff00ff00ff) << 8;
      v57 = (v57 & 0xffff0000ffff0000) >> 0x10 | (v57 & 0xffff0000ffff) << 0x10;
      v31 = ((LZCOUNT(v57 >> 0x20 | v57 << 0x20) as u64) >> 3) as i32;
      v66 = &mut v60[-v31 as i64 * 0x13 + -0x13] as *mut [u8; 16];
      if a1 != 0 { // branch-flip
        v12._8_8_ = 0;
        v12._0_8_ = v18._8_8_;
        v18._0_16_ = v12._0_16_ << 0x40;
        __RINvXs8_NtCs3D23YHuNlAj_7deltadb13buffer_anchorNtB6_12BufferAnchorNtNtCs8Mbv00yxnRz_4core4hash4Hash4hashNtCs8e1SvAfws52_6fxhash8FxHasherECs8IpwkmZUuEM_11thread_view(v66,v18);
        v34 = __RINvMs6_NtCs3fRkGY2FHAU_9hashbrown3rawINtB6_8RawTableTNtNtCs3D23YHuNlAj_7deltadb13buffer_anchor12BufferAnchorINtNtCshxvaOLs88l5_5alloc3vec3VecNtCs4f27QHmVCtk_11comment_set9CommentIdEEE4findNCINvNtB8_3map14equivalent_keyBQ_BQ_B1J_E0ECs8IpwkmZUuEM_11thread_view(&mut v27,v18._0_8_,v66);
        if v34 == 0 {
          /* kuna: unstructured goto to label_1029c6150 */ panic!("kuna: unstructured goto to label_1029c6150");
        }
      }
      else {
// label_1029c6150:
        v18._0_16_ = *v66;
        v94 = v60[-v31 as i64 * 0x13 + -0x11];
        v95 = v60[-v31 as i64 * 0x13 + -0x10];
        v28 = v60[-v31 as i64 * 0x13 + -0xf] as *mut i64;
        v96 = v60[-v31 as i64 * 0x13 + -0xe];
        v97 = v60[-v31 as i64 * 0x13 + -0xd] as *mut i64;
        v98 = v60[-v31 as i64 * 0x13 + -0xc];
        v99._0_16_ = *(&mut v60[-v31 as i64 * 0x13 + -0xb] as *mut [u8; 16]);
        v100._0_16_ = *(&mut v60[-v31 as i64 * 0x13 + -9] as *mut [u8; 16]);
        v101._0_16_ = *(&mut v60[-v31 as i64 * 0x13 + -7] as *mut [u8; 16]);
        v102._0_16_ = *(&mut v60[-v31 as i64 * 0x13 + -5] as *mut [u8; 16]);
        __RNvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB5_7HashMapNtNtCs3D23YHuNlAj_7deltadb13buffer_anchor12BufferAnchoruINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE6insertCs8IpwkmZUuEM_11thread_view(&mut v25,v18);
      }
      v47 = v47 - 1 & v47;
      v38 -= 1;
    }
  }
// label_1029c64cc:
  if v87._8_8_ != 0 {
    v64 = &mut v25[1];
    v38 = *v25;
    v47 = CONCAT17(-(0 <= v38),CONCAT16(-(b'\0' <= (((v38 as u64) >> 0x30) as u8)),CONCAT15(-(b'\0' <= (((v38 as u64) >> 0x28) as u8)),CONCAT14(-(b'\0' <= (((v38 as u64) >> 0x20) as u8)),CONCAT13(-(b'\0' <= (((v38 as u64) >> 0x18) as u8)),CONCAT12(-(b'\0' <= (((v38 as u64) >> 0x10) as u8)),CONCAT11(-(b'\0' <= (((v38 as u64) >> 8) as u8)),-(b'\0' <= (v38 as u8))))))))) & 0x8080808080808080;
    v63 = v25;
    v38 = v87._8_8_;
    loop {
      while v47 == 0 {
        v60 = &mut v64[1];
        v68 = *v64;
        v63 = &mut v63[-0x80];
        v47 = CONCAT17(-(0 <= v68),CONCAT16(-(b'\0' <= (((v68 as u64) >> 0x30) as u8)),CONCAT15(-(b'\0' <= (((v68 as u64) >> 0x28) as u8)),CONCAT14(-(b'\0' <= (((v68 as u64) >> 0x20) as u8)),CONCAT13(-(b'\0' <= (((v68 as u64) >> 0x18) as u8)),CONCAT12(-(b'\0' <= (((v68 as u64) >> 0x10) as u8)),CONCAT11(-(b'\0' <= (((v68 as u64) >> 8) as u8)),-(b'\0' <= (v68 as u8))))))))) & 0x8080808080808080;
        v64 = v60;
      }
      v57 = (v47 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v47 >> 7 & 0xff00ff00ff00ff) << 8;
      v57 = (v57 & 0xffff0000ffff0000) >> 0x10 | (v57 & 0xffff0000ffff) << 0x10;
      v60 = &mut v63[(LZCOUNT(v57 >> 0x20 | v57 << 0x20) & 0x78) * -2 + -0x10];
      v14._8_8_ = 0;
      v14._0_8_ = v18._8_8_;
      v18._0_16_ = v14._0_16_ << 0x40;
      __RINvXs8_NtCs3D23YHuNlAj_7deltadb13buffer_anchorNtB6_12BufferAnchorNtNtCs8Mbv00yxnRz_4core4hash4Hash4hashNtCs8e1SvAfws52_6fxhash8FxHasherECs8IpwkmZUuEM_11thread_view(v60,v18);
      __RINvMs6_NtCs3fRkGY2FHAU_9hashbrown3rawINtB6_8RawTableTNtNtCs3D23YHuNlAj_7deltadb13buffer_anchor12BufferAnchorbEE12remove_entryNCINvNtB8_3map14equivalent_keyBQ_BQ_bE0ECs8IpwkmZUuEM_11thread_view(v18,&mut a0[0x86],v18._0_8_,v60);
      v15._8_8_ = 0;
      v15._0_8_ = v22._8_8_;
      v22._0_16_ = v15._0_16_ << 0x40;
      __RINvXs8_NtCs3D23YHuNlAj_7deltadb13buffer_anchorNtB6_12BufferAnchorNtNtCs8Mbv00yxnRz_4core4hash4Hash4hashNtCs8e1SvAfws52_6fxhash8FxHasherECs8IpwkmZUuEM_11thread_view(v60,v22);
      __RINvMs6_NtCs3fRkGY2FHAU_9hashbrown3rawINtB6_8RawTableTNtNtCs3D23YHuNlAj_7deltadb13buffer_anchor12BufferAnchorINtNtNtNtCs82bWklYMk3w_3std11collections4hash3set7HashSetNtNtBU_5delta9ActorUuidINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEEEE12remove_entryNCINvNtB8_3map14equivalent_keyBQ_BQ_B1J_E0ECs8IpwkmZUuEM_11thread_view(v18,&mut a0[0x82],v22._0_8_,v60);
      if ((v18[0] != 0xff && (v103 != 0)) && ((v104 != 0 && (v68 = v104 * 0x11 + 0x19, v68 != 0)))) {
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v103 + v104 * -0x10 + -0x10,v68,8);
      }
      v47 = v47 - 1 & v47;
      v38 -= 1;
      if !(v38 != 0) {
        break;
      }
    }
  }
  v63 = &mut a0[0x8a];
  memcpy(v18,v19,0x1b8);
  if *(&mut a0[0x44] as *mut u8) != 0xff {
    __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtCs4f27QHmVCtk_11comment_set18CommentSetSnapshotNtCse3SEa0eTeop_9selection10DiffAnchorEECs8IpwkmZUuEM_11thread_view(&mut a0[0x43]);
  }
  v64 = &mut a0[0x8b];
  memcpy(&mut a0[0x43],v18,0x1b8);
  v60 = v21;
  v41 = *v63 as *mut i64;
  if v41 != core::ptr::null_mut__ {
    v38 = *v41;
    *v41 = v38 + -1;
    LORelease();
    if v38 == 1 {
      DataMemoryBarrier(2,1);
      __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map14CowHashMapNodeNtCs4f27QHmVCtk_11comment_set9CommentIdNtNtCs3D23YHuNlAj_7deltadb13buffer_anchor12BufferAnchorNtNtBL_9allocator12ArcAllocatorEE9drop_slowCsd3o7nXBhynO_6thread(v63);
    }
  }
  v41 = v20;
  *v63 = v60 as i64;
  v63 = *v64 as *mut i64;
  if v63 != core::ptr::null_mut__ {
    v38 = *v63;
    *v63 = v38 + -1;
    LORelease();
    if v38 == 1 {
      DataMemoryBarrier(2,1);
      __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map14CowHashMapNodeNtCs4f27QHmVCtk_11comment_set9CommentIdNtNtCs3D23YHuNlAj_7deltadb13buffer_anchor12BufferAnchorNtNtBL_9allocator12ArcAllocatorEE9drop_slowCsd3o7nXBhynO_6thread(v64);
    }
  }
  *v64 = v41 as i64;
  v30 = v87._8_8_ != 0;
  if (v86 != 0 && (v38 = v86 * 0x81 + 0x89, v38 != 0)) {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(&mut v25[v86 * -0x10 + -0x10],v38,8);
  }
  if v24 != 0 {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v84,v24 << 5,8);
  }
  return v30;
}