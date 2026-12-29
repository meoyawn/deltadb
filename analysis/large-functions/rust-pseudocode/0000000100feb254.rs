// Kuna 1.906 unsafe Rust pseudocode, not original or necessarily buildable source.
// Binary SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// Address: 0x100feb254
// Symbol: __RINvMs18_NtCs3D23YHuNlAj_7deltadb6clientNtB7_11LocalClient4forkNtNtB9_8worktree8WorktreeECs8hsSsqM5tuH_9delta_app
// Demangled: <deltadb::client::LocalClient>::fork::<deltadb::worktree::Worktree>

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RINvMs18_NtCs3D23YHuNlAj_7deltadb6clientNtB7_11LocalClient4forkNtNtB9_8worktree8WorktreeECs8hsSsqM5tuH_9delta_app(mut a0: *mut [u8; 16], mut a1: *mut u64, mut a2: *mut [u8; 16])
{
  let mut v1: u32; // stack - 0x2a8 | w26
  let mut v2: u64; // tmp
  let mut v3: *mut u8; // tmp
  let mut v4: [u8; 16]; // q0 | q2 | stack - 0x11f | stack - 0x148 | stack - 0x1b0 | stack - 0xf7 | x1:x0
  let mut v5: [u8; 16]; // q0 | stack - 0x11f | stack - 0x120 | stack - 0x128
  let mut v6: [u8; 16]; // d1 | q0 | q1 | stack - 0x11f | stack - 0x120 | stack - 0x128 | stack - 0x1a8 | stack - 0x1b0 | stack - 0xd0 | stack - 0xd8 | x24 | x25 | x3 | x8
  let mut v7: [u8; 16]; // q1 | stack - 0x10b | stack - 0x10f | stack - 0x110 | stack - 0x117 | stack - 0x118
  let mut v8: [u8; 16]; // d0 | q0 | q1 | stack - 0x10b | stack - 0x10f | stack - 0x110 | stack - 0x117 | stack - 0x118 | stack - 0x1a0 | stack - 0xb8 | stack - 0xc0
  let mut v9: [u8; 16]; // d1 | q0 | q1 | stack - 0x198 | stack - 0x1a0 | stack - 0xc0 | stack - 0xe3 | stack - 0xe7 | stack - 0xe8 | stack - 0xef | stack - 0xf0 | x11 | x9
  let mut v10: [u8; 16]; // q0 | q1 | q2 | ram 0x10956fc90 | stack - 0x280
  let mut v11: [u8; 16]; // q0 | q1 | ram 0x10956fca0 | stack - 0x290
  let mut v12: [u8; 16]; // q0 | stack - 0x268
  let mut v13: [u8; 7]; // stack - 0x1a7 | stack - 0xcd | stack - 0xd0 | w8 | w9
  let mut v14: [u8; 9]; // q0 | q1 | stack - 0x1a8 | stack - 0x1b0 | stack - 0xd0 | stack - 0xf8 | w9 | x10 | x8
  let mut v15: [u64; 2]; // stack - 0x230 | x22 | x3
  let mut v16: [u8; 16]; // q0 | stack - 0x240
  let mut v17: [u8; 16]; // stack - 0x210
  let mut v18: i64; // stack - 0x1e0 | stack - 0x2a8 | x8
  let mut v19: i64; // stack - 0x1c8 | stack - 0x2a8 | x8
  let mut v20: u64; // q1 | q4 | stack - 0x178 | stack - 0x98
  let mut v21: i64; // stack - 0x128 | x25 | x8
  let mut v22: *mut i64; // d0 | d5 | stack - 0x190 | stack - 0x2c0 | stack - 0xb0 | x12 | x21 | x8 | x9
  let mut v23: u64; // stack - 0x100 | stack - 0xc8 | x10 | x11 | x12 | x24 | x9
  let mut v24: *mut u64; // stack - 0x1e8 | x0 | x22 | x9
  let mut v25: *mut i64; // stack - 0xe0 | x2 | x24 | x8
  let mut v26: i64; // tmp_ldxn | x11 | x15 | x8
  let mut v27: u64; // d1 | stack - 0x1b0 | stack - 0xd0 | x0 | x22 | x25
  let mut v28: *mut u64; // stack - 0x1e8 | x0 | x22
  let mut v29: *mut u64; // x0 | x1 | x24 | x27
  let mut v30: i64; // x0
  let mut v31: u8; // w8
  let mut v32: u64; // stack - 0xd8 | x13 | x25 | x3 | x8
  let mut v33: u64; // x11 | x14 | x16 | x9
  let mut v34: bool; // w10
  let mut v35: *mut i64; // x11
  let mut v36: u64; // x0 | x12 | x16
  let mut v37: u8; // b0 | d0 | h0 | s0 | stack - 0x120 | stack - 0xf8 | w0 | w10 | w13 | w14 | w24 | w8
  let mut v38: i64; // x13
  let mut v39: u8; // b0 | b1 | d0 | h0 | h1 | s0 | w14
  let mut v40: i64; // stack - 0x1a8 | x15 | x20 | x25 | x28
  let mut v41: u64; // d0 | stack - 0x2c0 | stack - 0xe8 | x14 | x19 | x20 | x24 | x8 | x9
  let mut v42: *mut i64; // stack - 0x2a0 | x12 | x20 | x8 | x9
  let mut v43: u64; // d0 | d2 | stack - 0x2c0 | x10 | x11 | x12 | x13 | x14 | x15 | x16 | x17 | x19 | x20 | x9
  let mut v44: i64; // d0 | stack - 0x128 | x10 | x11 | x13 | x16 | x21 | x25
  let mut v45: *mut u64; // stack - 0x1d8 | stack - 0x270 | x23 | x9
  let mut v46: u64; // stack - 0x100 | stack - 0xc8 | x10 | x11 | x24 | x3
  let mut v47: *mut i64; // stack - 0x1c0 | stack - 0x270 | stack - 0xe0 | x2 | x23 | x24 | x8 | x9
  let mut v48: i64; // tmp_ldxn | x23 | x27 | x8 | x9
  let mut v49: i64; // d0 | stack - 0x110 | stack - 0x1b0 | tmp_ldxn | x0 | x1 | x10 | x15 | x25 | x26 | x28 | x8 | x9
  let mut v50: [u8; 16]; // d0 | q0
  let mut v51: u8; // h1 | s1
  let mut v52: u8; // s1
  let mut v53: u8; // d1 | s1
  let mut v54: u8; // d1
  let mut v55: u8; // d1
  let mut v56: u8; // d1
  let mut v57: u8; // d1
  let mut v58: i64; // d0 | stack - 0x290
  let mut v59: i64; // q0 | stack - 0x288
  let mut v60: u64; // stack - 0x270 | x0 | x8
  let mut v61: [u8; 16]; // q1 | stack - 0x258
  let mut v62: u64; // stack - 0x248 | x8
  let mut v63: [u8; 16]; // q1 | stack - 0x220
  let mut v64: [u8; 16]; // q1 | stack - 0x200 | stack - 0x220
  let mut v65: *mut u64; // stack - 0x1d8 | stack - 0x270 | x23 | x9
  let mut v66: i64; // stack - 0x1d0 | x8
  let mut v67: *mut i64; // stack - 0x1c0 | stack - 0x270 | x23 | x9
  let mut v68: i64; // stack - 0x1b8 | x8
  let mut v69: u64; // q0 | q5 | stack - 0x188 | stack - 0xa8 | x12 | x8
  let mut v70: i64; // d1 | d4 | stack - 0x180 | stack - 0xa0 | x10
  let mut v71: u64; // q1 | q4 | stack - 0x178 | stack - 0x98
  let mut v72: u64; // d3 | stack - 0x170 | stack - 0x90 | x8
  let mut v73: u64; // q3 | stack - 0x168 | stack - 0x88
  let mut v74: u64; // d2 | stack - 0x160 | stack - 0x80
  let mut v75: u64; // q2 | stack - 0x158 | stack - 0x78
  let mut v76: *mut i64; // d0 | stack - 0x150 | x10 | x8
  let mut v77: u64; // q0 | stack - 0x148 | x11
  let mut v78: *mut i64; // d0 | d3 | stack - 0x140 | x10
  let mut v79: i64; // q0 | q3 | stack - 0x138 | x9
  let mut v80: u64; // stack - 0x130 | x12
  let mut v81: u8; // stack - 0x120 | w0 | w10 | w24
  let mut v82: [u8; 7]; // stack - 0x11f
  let mut v83: u8; // stack - 0x118
  let mut v84: [u8; 7]; // stack - 0x117
  let mut v85: u8; // stack - 0x110
  let mut v86: u32; // stack - 0x10f | w5
  let mut v87: [u8; 3]; // stack - 0x10b
  let mut v88: u64; // stack - 0x108 | x9
  let mut v89: u8; // stack - 0xf8 | w11 | w8
  let mut v90: [u8; 7]; // stack - 0xf7
  let mut v91: u8; // stack - 0xf0
  let mut v92: [u8; 7]; // stack - 0xef
  let mut v93: u8; // stack - 0xe8
  let mut v94: u32; // stack - 0xe7
  let mut v95: [u8; 3]; // stack - 0xe3
  let mut v96: u64; // stack - 0xd0 | stack - 0xd8 | x25 | x3
  let mut v97: *mut i64; // d0 | d5 | q0 | stack - 0x190 | stack - 0xb0
  let mut v98: [u8; 16]; // d1 | d4 | q0 | q5 | stack - 0x180 | stack - 0x188 | stack - 0xa0 | stack - 0xa8
  let mut v99: u64; // d3 | stack - 0x170 | stack - 0x90 | x8
  let mut v100: u64; // q3 | stack - 0x168 | stack - 0x88
  let mut v101: u64; // d2 | stack - 0x160 | stack - 0x80
  let mut v102: u64; // q2 | stack - 0x158 | stack - 0x78
  
  v48 = *(&mut a2[2][8] as *mut i64);
  if 0x7fffffffffffffff <= *((v48 + 0x10) as *mut u64) { // branch-flip
    __RNvNtCs8Mbv00yxnRz_4core4cell30panic_already_mutably_borrowed(0x10957cac8);
// label_100fec46c:
    __RNvNtCs8Mbv00yxnRz_4core4cell30panic_already_mutably_borrowed(0x10957c988);
// label_100fec478:
    __RNvNtCs8Mbv00yxnRz_4core4cell30panic_already_mutably_borrowed(0x10956fc30);
// label_100fec484:
    __RNvNtCs8Mbv00yxnRz_4core4cell30panic_already_mutably_borrowed(0x10956fc48);
// label_100fec490:
    __RNvNtCs8Mbv00yxnRz_4core4cell30panic_already_mutably_borrowed(0x10956fc60);
// label_100fec49c:
    __RNvNtCs8Mbv00yxnRz_4core4cell30panic_already_mutably_borrowed(0x10956fc78);
  }
  else {
    *((v48 + 0x10) as *mut u64) = *((v48 + 0x10) as *mut u64) + 1;
    __RNvXs0_NtCs3D23YHuNlAj_7deltadb7historyNtB5_14HistoryVersionNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(v12,v48 + 0x280);
    *((v48 + 0x10) as *mut i64) = *((v48 + 0x10) as *mut i64) + -1;
    v42 = *a1 as *mut i64;
    v27 = __RNvMs4_NtCs3D23YHuNlAj_7deltadb7historyNtB5_14HistoryVersion13max_timestamp(v12);
    __RNvMsY_NtCs3D23YHuNlAj_7deltadb6clientNtB5_6Client8actor_id(v13,&mut v42[2]);
    v14[8] = 1;
    v14._0_8_ = v27 as *mut i64;
    __RNvMsp_NtCs3D23YHuNlAj_7deltadb5deltaNtB5_5Clock7observe(&mut v42[0xa7],v14);
    if 0x7fffffffffffffff <= *((v48 + 0x10) as *mut u64) {
      /* kuna: unstructured goto to label_100fec46c */ panic!("kuna: unstructured goto to label_100fec46c");
    }
    v16._0_16_ = *((v48 + 0x460) as *mut [u8; 16]);
    __RNvMsp_NtCs3D23YHuNlAj_7deltadb5deltaNtB5_5Clock4next(v15,&mut v42[0xa7]);
    v64._0_16_ = v63._0_16_;
    if 0x7fffffffffffffff <= *((v48 + 0x10) as *mut u64) {
      /* kuna: unstructured goto to label_100fec478 */ panic!("kuna: unstructured goto to label_100fec478");
    }
    v1 = *((v48 + 0x2a8) as *mut u32);
    v28 = __RNvMs18_NtCs3D23YHuNlAj_7deltadb6clientNtB6_11LocalClient14track_timeline(a1,v16,v17,v15[0],__RNvMsY_NtCs3D23YHuNlAj_7deltadb6clientNtB5_6Client25supported_history_version(&mut v42[2]),0) as *mut u64;
    v24 = v28;
    v32 = *v28;
    *v28 = v32 + 1;
    if 0xffffffffffffffff <= v32 {
      (*(SoftwareBreakpoint(1,0x100fec460) as *mut *const ()))(); // jump-as-call, return-dupe
      return;
    }
    if 0x7fffffffffffffff <= *((v48 + 0x10) as *mut u64) {
      /* kuna: unstructured goto to label_100fec484 */ panic!("kuna: unstructured goto to label_100fec484");
    }
    *((v48 + 0x10) as *mut u64) = *((v48 + 0x10) as *mut u64) + 1;
    v14._0_8_ = *((v48 + 0x2b0) as *mut *mut i64);
    v49 = *v14._0_8_;
    v22 = *((v48 + 0x2c8) as *mut *mut i64);
    v14._8_8_ = (CONCAT17(-(0 <= v49),CONCAT16(-(b'\0' <= (((v49 as u64) >> 0x30) as u8)),CONCAT15(-(b'\0' <= (((v49 as u64) >> 0x28) as u8)),CONCAT14(-(b'\0' <= (((v49 as u64) >> 0x20) as u8)),CONCAT13(-(b'\0' <= (((v49 as u64) >> 0x18) as u8)),CONCAT12(-(b'\0' <= (((v49 as u64) >> 0x10) as u8)),CONCAT11(-(b'\0' <= (((v49 as u64) >> 8) as u8)),-(b'\0' <= (v49 as u8))))))))) & 0x8080808080808080) as *mut u64;
    v9._8_8_ = v14._0_8_ as i64 + *((v48 + 0x2b8) as *mut i64) + 1;
    v9._0_8_ = &mut v14._0_8_[1] as u64;
    __RNvXNtNtCshxvaOLs88l5_5alloc3vec21spec_from_iter_nestedINtB4_3VecNtNtCs3D23YHuNlAj_7deltadb7history10RegisterIdEINtB2_18SpecFromIterNestedB11_INtNtNtNtCs8Mbv00yxnRz_4core4iter8adapters6copied6CopiedINtNtNtNtCs82bWklYMk3w_3std11collections4hash3map4KeysB11_INtNtB6_5boxed3BoxDNtNtB15_6client11AnyRegisterEL_EEEE9from_iterCs8hsSsqM5tuH_9delta_app(&mut v18,v14);
    v49 = *((v48 + 0x10) as *mut i64);
    *((v48 + 0x10) as *mut i64) = v49 + -1;
    if v49 <= 0 {
      /* kuna: unstructured goto to label_100fec490 */ panic!("kuna: unstructured goto to label_100fec490");
    }
    *((v48 + 0x10) as *mut i64) = v49;
    v76 = *((v48 + 0x2d0) as *mut *mut i64);
    v78 = &mut v76[1];
    v49 = *v76;
    v79 = v76 as i64 + *((v48 + 0x2d8) as *mut i64) + 1;
    v77 = CONCAT17(-(0 <= v49),CONCAT16(-(b'\0' <= (((v49 as u64) >> 0x30) as u8)),CONCAT15(-(b'\0' <= (((v49 as u64) >> 0x28) as u8)),CONCAT14(-(b'\0' <= (((v49 as u64) >> 0x20) as u8)),CONCAT13(-(b'\0' <= (((v49 as u64) >> 0x18) as u8)),CONCAT12(-(b'\0' <= (((v49 as u64) >> 0x10) as u8)),CONCAT11(-(b'\0' <= (((v49 as u64) >> 8) as u8)),-(b'\0' <= (v49 as u8))))))))) & 0x8080808080808080;
    v80 = *((v48 + 0x2e8) as *mut u64);
    v10._8_8_ = 0;
    v10._0_8_ = v14._8_8_ as u64;
    v14._0_16_ = v10._0_16_ << 0x40;
    v70 = 0;
    __RNvXNtNtCshxvaOLs88l5_5alloc3vec14spec_from_iterINtB4_3VecTNtNtCs3D23YHuNlAj_7deltadb7history5MapIdNtNtCs8Mbv00yxnRz_4core3any6TypeIdEEINtB2_12SpecFromIterBU_INtNtNtNtB1D_4iter8adapters7flatten7FlatMapINtNtNtNtCs82bWklYMk3w_3std11collections4hash3map4IterBV_INtB3g_7HashMapB1z_INtNtB6_5boxed3BoxDNtNtNtBZ_6client3map6AnyMapEL_EINtNtB1D_4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEEEINtNtB2B_3map3MapINtB3g_4KeysB1z_B4r_ENCNCINvMs18_B4O_NtB4O_11LocalClient18fork_from_metadataNtCsd3o7nXBhynO_6thread10ThreadDataE00ENCB72_0EE9from_iterCs8hsSsqM5tuH_9delta_app(&mut v19,v14);
    v49 = *((v48 + 0x10) as *mut i64);
    *((v48 + 0x10) as *mut i64) = v49 + -1;
    if v49 <= 0 {
      /* kuna: unstructured goto to label_100fec49c */ panic!("kuna: unstructured goto to label_100fec49c");
    }
    *((v48 + 0x10) as *mut i64) = v49;
    if v28[2] == 0 {
      v28[2] = 0xffffffffffffffff;
      v49 = **((v48 + 0x268) as *mut *mut i64);
      **((v48 + 0x268) as *mut *mut i64) = v49 + 1;
      if 0 <= v49 {
        v41 = *((v48 + 0x268) as *mut u64);
        v49 = *(v28[0x4d] as *mut i64);
        *(v28[0x4d] as *mut i64) = v49 + -1;
        LORelease();
        v32 = v15[0];
        if v49 == 1 {
          DataMemoryBarrier(2,1);
          __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map14CowHashMapNodeNtNtCs3D23YHuNlAj_7deltadb7history10RegisterIdNtB1O_13RegisterEntryNtNtBL_9allocator12ArcAllocatorEE9drop_slowB1Q_(&mut v28[0x4d]);
          v32 = v15[0];
        }
        v28[0x4d] = v41;
        v49 = **((v48 + 0x270) as *mut *mut i64);
        **((v48 + 0x270) as *mut *mut i64) = v49 + 1;
        if v49 < 0 {
          (*(SoftwareBreakpoint(1,0x100fec460) as *mut *const ()))();
          return;
        }
        v41 = *((v48 + 0x270) as *mut u64);
        v49 = *(v28[0x4e] as *mut i64);
        *(v28[0x4e] as *mut i64) = v49 + -1;
        LORelease();
        if v49 == 1 {
          DataMemoryBarrier(2,1);
          __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map14CowHashMapNodeNtNtCs3D23YHuNlAj_7deltadb7history5MapIdINtBJ_10CowHashMapNtNtCs4z3ic4TTpvl_5bytes5bytes5BytesNtB1O_9MapValuesNtNtBL_9allocator12ArcAllocatorEB3y_EE9drop_slowB1Q_(&mut v28[0x4e]);
        }
        v28[0x4e] = v41;
        v49 = **((v48 + 0x260) as *mut *mut i64);
        **((v48 + 0x260) as *mut *mut i64) = v49 + 1;
        if v49 < 0 {
          (*(SoftwareBreakpoint(1,0x100fec460) as *mut *const ()))();
          return;
        }
        v41 = *((v48 + 0x260) as *mut u64);
        v49 = *(v28[0x4c] as *mut i64);
        *(v28[0x4c] as *mut i64) = v49 + -1;
        LORelease();
        if v49 == 1 {
          DataMemoryBarrier(2,1);
          __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map14CowHashMapNodeNtNtCs3D23YHuNlAj_7deltadb7history15ScratchBufferIdINtNtB1Q_4text4TextNtNtB1Q_5delta7DeltaIdNtNtBL_9allocator12ArcAllocatorEB3g_EE9drop_slowB1Q_(&mut v28[0x4c]);
        }
        v28[0x4c] = v41;
        v49 = **((v48 + 0x278) as *mut *mut i64);
        **((v48 + 0x278) as *mut *mut i64) = v49 + 1;
        if v49 < 0 {
          (*(SoftwareBreakpoint(1,0x100fec460) as *mut *const ()))();
          return;
        }
        v41 = *((v48 + 0x278) as *mut u64);
        v49 = *(v28[0x4f] as *mut i64);
        *(v28[0x4f] as *mut i64) = v49 + -1;
        LORelease();
        if v49 == 1 {
          DataMemoryBarrier(2,1);
          __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map14CowHashMapNodeNtNtCs3D23YHuNlAj_7deltadb7history10WorktreeIdINtB1O_16WorktreeSnapshotNtNtBL_9allocator12ArcAllocatorNtB1O_12WorktreeFileEB2V_EE9drop_slowB1Q_(&mut v28[0x4f]);
        }
        v28[0x4f] = v41;
        __RNvXsg_NtCs3fRkGY2FHAU_9hashbrown3rawINtB5_8RawTableTNtNtCs3D23YHuNlAj_7deltadb7history10RegisterIdINtNtCshxvaOLs88l5_5alloc5boxed3BoxDNtNtBT_6client11AnyRegisterEL_EEENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCs8hsSsqM5tuH_9delta_app(&mut v28[0x56]);
        v11 = dat_10956fca0;
        v10._0_16_ = dat_10956fc90;
        *(&mut v28[0x56] as *mut [u8; 16]) = dat_10956fc90;
        *(&mut v28[0x58] as *mut [u8; 16]) = v11;
        __RNvXsg_NtCs3fRkGY2FHAU_9hashbrown3rawINtB5_8RawTableTNtNtCs3D23YHuNlAj_7deltadb7history5MapIdINtNtNtNtCs82bWklYMk3w_3std11collections4hash3map7HashMapNtNtCs8Mbv00yxnRz_4core3any6TypeIdINtNtCshxvaOLs88l5_5alloc5boxed3BoxDNtNtNtBT_6client3map6AnyMapEL_EINtNtB2s_4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEEEENtNtNtB2s_3ops4drop4Drop4dropCs8hsSsqM5tuH_9delta_app(&mut v28[0x5a]);
        *(&mut v28[0x5a] as *mut [u8; 16]) = v10._0_16_;
        *(&mut v28[0x5c] as *mut [u8; 16]) = v11;
        __RNvXsg_NtCs3fRkGY2FHAU_9hashbrown3rawINtB5_8RawTableTNtNtCs3D23YHuNlAj_7deltadb7history8BufferIdNtNtBT_6client15BufferObserversEENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCs8hsSsqM5tuH_9delta_app(&mut v28[0x5e]);
        *(&mut v28[0x5e] as *mut [u8; 16]) = v10._0_16_;
        *(&mut v28[0x60] as *mut [u8; 16]) = v11;
        __RNvXsg_NtCs3fRkGY2FHAU_9hashbrown3rawINtB5_8RawTableTNtNtCs3D23YHuNlAj_7deltadb7history10RegisterIdNtNtBT_6client17RegisterObserversEENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCs8hsSsqM5tuH_9delta_app(&mut v28[0x62]);
        *(&mut v28[0x62] as *mut [u8; 16]) = v10._0_16_;
        *(&mut v28[100] as *mut [u8; 16]) = v11;
        __RNvXsg_NtCs3fRkGY2FHAU_9hashbrown3rawINtB5_8RawTableTNtNtCs3D23YHuNlAj_7deltadb7history10RegisterIdNtNtBT_6client17RegisterObserversEENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCs8hsSsqM5tuH_9delta_app(&mut v28[0x66]);
        *(&mut v28[0x66] as *mut [u8; 16]) = v10._0_16_;
        *(&mut v28[0x68] as *mut [u8; 16]) = v11;
        __RNvXso_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtNtCs3D23YHuNlAj_7deltadb6client13WriteObserverENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCs8hsSsqM5tuH_9delta_app(&mut v28[3]);
        if v28[3] != 0 {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v28[4],v28[3] << 5,8);
        }
        v28[3] = 0;
        v28[4] = 8;
        v60 = 8;
        v28[5] = 0;
        v41 = *((v48 + 0x58) as *mut u64);
        if v41 != 0 {
          v49 = *((v48 + 0x50) as *mut i64);
          v46 = v41 * 0x80;
          __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
          v60 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v46,8);
          if v60 == 0 {
            __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(8,v46); // return-dupe, warn: funcboundflow: fall-through reached the next function entry; truncating flow here
          }
          v44 = 0;
          v43 = v41;
          loop {
            if v46 - v44 == 0 {
              break;
            }
            v43 -= 1;
            v40 = v49 + 0x80;
            v29 = (v60 + v44) as *mut u64;
            v76 = *((v49 + 0x60) as *mut *mut i64);
            v77 = *((v49 + 0x68) as *mut u64);
            v78 = *((v49 + 0x70) as *mut *mut i64);
            v79 = *((v49 + 0x78) as *mut i64);
            v97 = *((v49 + 0x20) as *mut *mut i64);
            v8._8_8_ = *((v49 + 0x18) as *mut u64);
            v98._0_16_ = *((v49 + 0x28) as *mut [u8; 16]);
            __RNvXs0_NtCs3D23YHuNlAj_7deltadb7historyNtB5_14HistoryVersionNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v20,v49 + 0x38);
            __RNvXsa_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtNtCs3D23YHuNlAj_7deltadb7history12HistoryDeltaENtNtCs8Mbv00yxnRz_4core5clone5Clone5cloneCs8hsSsqM5tuH_9delta_app(v6,v49);
            v9._0_16_ = v8._0_16_;
            v14._0_16_ = v6._0_16_;
            v72 = v99;
            v73 = v100;
            v74 = v101;
            v75 = v102;
            v22 = v97;
            v69 = v98._0_8_;
            v70 = v98._8_8_;
            v71 = v20;
            v29[8] = v99;
            v29[9] = v100;
            v29[10] = v101;
            v29[0xb] = v102;
            v4._8_8_ = v77;
            v4._0_8_ = v76 as u64;
            *(&mut v29[0xc] as *mut [u8; 16]) = v4._0_16_;
            v29[0xe] = v78 as u64;
            v29[0xf] = v79;
            *v29 = v6._0_8_;
            v29[1] = v6._8_8_;
            *(&mut v29[2] as *mut [u8; 16]) = v8._0_16_;
            v44 += 0x80;
            v29[4] = v97 as u64;
            v29[5] = v98._0_8_;
            v29[6] = v98._8_8_;
            v29[7] = v20;
            v49 = v40;
            if !(v43 != 0) {
              break;
            }
          }
        }
        v43 = v28[0xb];
        if v43 != 0 {
          v47 = v28[10] as *mut i64;
          loop {
            if 2 <= (v47[0xb] as u64) {
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v47[7],v47[0xb] << 5,8);
            }
            __RNvXso_NtCshxvaOLs88l5_5alloc3vecINtB5_3VecNtNtCs3D23YHuNlAj_7deltadb7history12HistoryDeltaENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCs8hsSsqM5tuH_9delta_app(v47);
            if *v47 != 0 {
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v47[1],*v47 * 0x110,8);
            }
            v47 = &mut v47[0x10];
            v43 -= 1;
            if !(v43 != 0) {
              break;
            }
          }
        }
        if v28[9] != 0 {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v28[10],v28[9] << 7,8);
        }
        v28[9] = v41;
        v28[10] = v60;
        v28[0xb] = v41;
        __RNvXs0_NtCs3D23YHuNlAj_7deltadb7historyNtB5_14HistoryVersionNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v21,v12);
        v14._0_16_ = *((v48 + 0xa8) as *mut [u8; 16]);
        v9._0_16_ = *((v48 + 0xb8) as *mut [u8; 16]);
        __RNvXs0_NtCs3D23YHuNlAj_7deltadb7historyNtB5_14HistoryVersionNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone(&mut v22,v12);
        v97 = v22;
        v98._8_8_ = v70;
        v98._0_8_ = v69;
        v20 = v71;
        v99 = v72;
        v6._0_16_ = v14._0_16_;
        v8._0_16_ = v9._0_16_;
        v31 = *(&mut v28[0x2d] as *mut u8);
        if v31 != 0xff {
          if 2 <= v28[0x47] {
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v28[0x43],v28[0x47] << 5,8);
            v31 = *(&mut v28[0x2d] as *mut u8);
          }
          if (v31 != 0x2 && (2 <= v28[0x34])) {
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v28[0x30],v28[0x34] << 5,8);
          }
          if *(&mut v28[0x36] as *mut u8) != 0x2 {
            if 2 <= v28[0x41] {
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v28[0x3d],v28[0x41] << 5,8);
            }
            (**((v28[0x39] + 0x20) as *mut *mut *const ()))(v28[0x3c],v28[0x3a],v28[0x3b]);
          }
        }
        v28[0x30] = v97 as u64;
        v28[0x31] = v98._0_8_;
        v28[0x32] = v98._8_8_;
        v28[0x33] = v20;
        v28[0x34] = v99;
        v28[0x2c] = v6._0_8_;
        v28[0x2d] = v6._8_8_;
        v28[0x2e] = v8._0_8_;
        v28[0x2f] = v8._8_8_;
        *(&mut v28[0x36] as *mut u8) = 2;
        v28[0x47] = v88;
        v5[8] = v81;
        v5._0_8_ = v21;
        v5._9_7_ = v82;
        v7._1_7_ = v84;
        v7[0] = v83;
        v7[8] = v85;
        v7._9_4_ = v86;
        v7._13_3_ = v87;
        *(&mut v28[0x43] as *mut [u8; 16]) = v5._0_16_;
        *(&mut v28[0x45] as *mut [u8; 16]) = v7._0_16_;
        if 2 <= v28[0x54] {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*(*(&mut v28[0x50] as *mut [u8; 16]) as *mut u64),v28[0x54] << 5,8);
        }
        *(&mut v28[0x50] as *mut [u8; 16]) = v12._0_16_;
        *(&mut v28[0x52] as *mut [u8; 16]) = v61._0_16_;
        v28[0x54] = v62;
        *(&mut v28[0x55] as *mut u32) = v1;
        v28[2] = v28[2] + 1;
        *((v48 + 0x10) as *mut i64) = *((v48 + 0x10) as *mut i64) + -1;
        if v66 != 0 {
          v45 = v65;
// label_100feb93c:
          v37 = *(&mut v45[1] as *mut u8);
          if v37 == 0xff {
            /* kuna: unstructured goto to label_100febd70 */ panic!("kuna: unstructured goto to label_100febd70");
          }
          v23 = *v45;
          v4._0_16_ = *((v45 as i64 + 9) as *mut [u8; 16]);
          v92 = SUB167(v4._0_16_,8);
          v91 = SUB161(v4._0_16_,7);
          v90 = SUB167(v4._0_16_,0);
          v41 = v45[3];
          v95 = (v41 >> 0x28) as [u8; 3];
          v94 = (v41 >> 8) as u32;
          v93 = v41 as u8;
          v41 = v28[2];
          v89 = v37;
          if 0x7fffffffffffffff <= v41 {
            __RNvNtCs8Mbv00yxnRz_4core4cell30panic_already_mutably_borrowed(0x10956fd28);
            /* kuna: unstructured goto to label_100fec3f8 */ panic!("kuna: unstructured goto to label_100fec3f8");
          }
          v28[2] = v41 + 1;
          v49 = __RINvMsk_NtCs2EvyNBZUBuT_17delta_collections12cow_hash_mapINtB6_10CowHashMapNtNtCs3D23YHuNlAj_7deltadb7history10RegisterIdNtB1d_13RegisterEntryNtNtB8_9allocator12ArcAllocatorE3getB1b_ECs8hsSsqM5tuH_9delta_app(v28[0x4d],&mut v23);
          if v49 != 0 {
            (*(**((v49 + 0x20) as *mut *mut u64) as *mut *const ()))(&mut v21,v49 + 0x38,*((v49 + 0x28) as *mut u64),*((v49 + 0x30) as *mut u64));
            v28[2] = v28[2] - 1;
            v41 = *((v48 + 0x10) as *mut u64);
            if v41 <= 0x7ffffffffffffffe {
              *((v48 + 0x10) as *mut u64) = v41 + 1;
              if *((v48 + 0x2c8) as *mut i64) != 0 {
                if v89 as u64 != 2 { // branch-flip
                  v43 = v89 as u64 ^ (v23 * 0x517cc1b727220a95 >> 0x3b | v23 * 0x2f9836e4e44152a0);
                  if v89 & 1 != 0 { // branch-flip
                    v33 = CONCAT17(v91,v90) ^ (v43 * 0x517cc1b727220a95 >> 0x3b | v43 * 0x2f9836e4e44152a0);
                    v43 = CONCAT17(v93,v92);
                  }
                  else {
                    v43 = (v43 * 0x517cc1b727220a95 >> 0x3b | v43 * 0x2f9836e4e44152a0) ^ 0x14;
                    v43 = CONCAT17(v91,v90) ^ (v43 * 0x517cc1b727220a95 >> 0x3b | v43 * 0x2f9836e4e44152a0);
                    v33 = CONCAT17(v93,v92) ^ (v43 * 0x517cc1b727220a95 >> 0x3b | v43 * 0x2f9836e4e44152a0);
                    v43 = v94 as u64;
                  }
                  v43 ^= v33 * 0x517cc1b727220a95 >> 0x3b | v33 * 0x2f9836e4e44152a0;
                }
                else {
                  v43 = CONCAT17(v91,v90) ^ 0xa230ac173e8d4844;
                  v43 = CONCAT17(v93,v92) ^ (v43 * 0x517cc1b727220a95 >> 0x3b | v43 * 0x2f9836e4e44152a0);
                }
                v43 *= 0x517cc1b727220a95;
                v33 = *((v48 + 0x2b8) as *mut u64);
                v49 = *((v48 + 0x2b0) as *mut i64);
                v37 = (v43 >> 0x39) as u8;
                if v89 != 2 { // branch-flip
                  if v89 & 1 != 0 { // branch-flip
                    v44 = 0;
                    v43 &= v33;
                    v3 = (v49 + v43) as *mut u8;
                    v39 = *v3;
                    v51 = v3[1];
                    v52 = v3[2];
                    v53 = v3[3];
                    v54 = v3[4];
                    v55 = v3[5];
                    v56 = v3[6];
                    v57 = v3[7];
                    v36 = CONCAT17(-(v57 == v37),CONCAT16(-(v56 == v37),CONCAT15(-(v55 == v37),CONCAT14(-(v54 == v37),CONCAT13(-(v53 == v37),CONCAT12(-(v52 == v37),CONCAT11(-(v51 == v37),-(v39 == v37)))))))) & 0x8080808080808080;
// label_100febad0:
                    if v36 != 0 {
                      v2 = (v36 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v36 >> 7 & 0xff00ff00ff00ff) << 8;
                      v2 = (v2 & 0xffff0000ffff0000) >> 0x10 | (v2 & 0xffff0000ffff) << 0x10;
                      v40 = v49 + (v43 + ((LZCOUNT(v2 >> 0x20 | v2 << 0x20) as u64) >> 3) & v33) * -0x30;
                      if ((*((v40 + -0x28) as *mut u8) != 2 && (v23 == *((v40 + -0x30) as *mut u64) && v89 == *((v40 + -0x28) as *mut u8))) && (CONCAT17(v93,v92) == *((v40 + -0x1f) as *mut i64) && CONCAT17(v91,v90) == *((v40 + -0x27) as *mut i64))) {
                        /* kuna: unstructured goto to label_100febc48 */ panic!("kuna: unstructured goto to label_100febc48");
                      }
                      v36 = v36 - 1 & v36;
                      /* kuna: unstructured goto to label_100febad0 */ panic!("kuna: unstructured goto to label_100febad0");
                    }
                    if NEON_umaxv(CONCAT17(-(v57 == 0xff),CONCAT16(-(v56 == 0xff),CONCAT15(-(v55 == 0xff),CONCAT14(-(v54 == 0xff),CONCAT13(-(v53 == 0xff),CONCAT12(-(v52 == 0xff),CONCAT11(-(v51 == 0xff),-(v39 == 0xff)))))))),1) & 1 == 0 {
                      v44 += 8;
                      v43 = v43 + v44 & v33;
                      v3 = (v49 + v43) as *mut u8;
                      v39 = *v3;
                      v51 = v3[1];
                      v52 = v3[2];
                      v53 = v3[3];
                      v54 = v3[4];
                      v55 = v3[5];
                      v56 = v3[6];
                      v57 = v3[7];
                      v36 = CONCAT17(-(v57 == v37),CONCAT16(-(v56 == v37),CONCAT15(-(v55 == v37),CONCAT14(-(v54 == v37),CONCAT13(-(v53 == v37),CONCAT12(-(v52 == v37),CONCAT11(-(v51 == v37),-(v39 == v37)))))))) & 0x8080808080808080;
                      /* kuna: unstructured goto to label_100febad0 */ panic!("kuna: unstructured goto to label_100febad0");
                    }
                  }
                  else {
                    v44 = 0;
                    v43 &= v33;
                    v3 = (v49 + v43) as *mut u8;
                    v39 = *v3;
                    v51 = v3[1];
                    v52 = v3[2];
                    v53 = v3[3];
                    v54 = v3[4];
                    v55 = v3[5];
                    v56 = v3[6];
                    v57 = v3[7];
                    v36 = CONCAT17(-(v57 == v37),CONCAT16(-(v56 == v37),CONCAT15(-(v55 == v37),CONCAT14(-(v54 == v37),CONCAT13(-(v53 == v37),CONCAT12(-(v52 == v37),CONCAT11(-(v51 == v37),-(v39 == v37)))))))) & 0x8080808080808080;
// label_100febb7c:
                    if v36 != 0 {
                      v2 = (v36 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v36 >> 7 & 0xff00ff00ff00ff) << 8;
                      v2 = (v2 & 0xffff0000ffff0000) >> 0x10 | (v2 & 0xffff0000ffff) << 0x10;
                      v40 = v49 + (v43 + ((LZCOUNT(v2 >> 0x20 | v2 << 0x20) as u64) >> 3) & v33) * -0x30;
                      if ((*((v40 + -0x28) as *mut u8) != 2 && (v23 == *((v40 + -0x30) as *mut u64) && v89 == *((v40 + -0x28) as *mut u8))) && (v32 = v94 as u64, (CONCAT17(v91,v90) == *((v40 + -0x27) as *mut i64) && CONCAT17(v93,v92) == *((v40 + -0x1f) as *mut i64)) && v32 == *((v40 + -0x17) as *mut u32))) {
                        /* kuna: unstructured goto to label_100febc48 */ panic!("kuna: unstructured goto to label_100febc48");
                      }
                      v36 = v36 - 1 & v36;
                      /* kuna: unstructured goto to label_100febb7c */ panic!("kuna: unstructured goto to label_100febb7c");
                    }
                    if NEON_umaxv(CONCAT17(-(v57 == 0xff),CONCAT16(-(v56 == 0xff),CONCAT15(-(v55 == 0xff),CONCAT14(-(v54 == 0xff),CONCAT13(-(v53 == 0xff),CONCAT12(-(v52 == 0xff),CONCAT11(-(v51 == 0xff),-(v39 == 0xff)))))))),1) & 1 == 0 {
                      v44 += 8;
                      v43 = v43 + v44 & v33;
                      v3 = (v49 + v43) as *mut u8;
                      v39 = *v3;
                      v51 = v3[1];
                      v52 = v3[2];
                      v53 = v3[3];
                      v54 = v3[4];
                      v55 = v3[5];
                      v56 = v3[6];
                      v57 = v3[7];
                      v36 = CONCAT17(-(v57 == v37),CONCAT16(-(v56 == v37),CONCAT15(-(v55 == v37),CONCAT14(-(v54 == v37),CONCAT13(-(v53 == v37),CONCAT12(-(v52 == v37),CONCAT11(-(v51 == v37),-(v39 == v37)))))))) & 0x8080808080808080;
                      /* kuna: unstructured goto to label_100febb7c */ panic!("kuna: unstructured goto to label_100febb7c");
                    }
                  }
                }
                else {
                  v44 = 0;
                  loop {
                    v43 &= v33;
                    v27 = *((v49 + v43) as *mut u64);
                    v39 = ((v27 as u64) >> 8) as u8;
                    v51 = ((v27 as u64) >> 0x10) as u8;
                    v52 = ((v27 as u64) >> 0x18) as u8;
                    v53 = ((v27 as u64) >> 0x20) as u8;
                    v54 = ((v27 as u64) >> 0x28) as u8;
                    v55 = ((v27 as u64) >> 0x30) as u8;
                    v56 = ((v27 as u64) >> 0x38) as u8;
                    v36 = CONCAT17(-(v56 == v37),CONCAT16(-(v55 == v37),CONCAT15(-(v54 == v37),CONCAT14(-(v53 == v37),CONCAT13(-(v52 == v37),CONCAT12(-(v51 == v37),CONCAT11(-(v39 == v37),-(v27 as u8 == v37)))))))) & 0x8080808080808080;
                    while v36 != 0 {
                      v2 = (v36 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v36 >> 7 & 0xff00ff00ff00ff) << 8;
                      v2 = (v2 & 0xffff0000ffff0000) >> 0x10 | (v2 & 0xffff0000ffff) << 0x10;
                      v40 = v49 + (v43 + ((LZCOUNT(v2 >> 0x20 | v2 << 0x20) as u64) >> 3) & v33) * -0x30;
                      if (*((v40 + -0x28) as *mut u8) == 0x2 && (CONCAT17(v93,v92) == *((v40 + -0x1f) as *mut i64) && CONCAT17(v91,v90) == *((v40 + -0x27) as *mut i64))) {
                        /* kuna: unstructured goto to label_100febc48 */ panic!("kuna: unstructured goto to label_100febc48");
                      }
                      v36 = v36 - 1 & v36;
                    }
                    if NEON_umaxv(CONCAT17(-(v56 == 0xff),CONCAT16(-(v55 == 0xff),CONCAT15(-(v54 == 0xff),CONCAT14(-(v53 == 0xff),CONCAT13(-(v52 == 0xff),CONCAT12(-(v51 == 0xff),CONCAT11(-(v39 == 0xff),-(v27 as u8 == 0xff)))))))),1) & 1 != 0 {
                      break;
                    }
                    v44 += 8;
                    v43 += v44;
                  }
                }
              }
              *((v48 + 0x10) as *mut u64) = v41;
              (**((v21 + 0x20) as *mut *mut *const ()))(CONCAT35(v87,CONCAT41(v86,v85)),CONCAT71(v82,v81),CONCAT71(v84,v83));
              /* kuna: unstructured goto to label_100feba1c */ panic!("kuna: unstructured goto to label_100feba1c");
            }
            /* kuna: unstructured goto to label_100fec404 */ panic!("kuna: unstructured goto to label_100fec404");
          }
          v28[2] = v41;
          /* kuna: unstructured goto to label_100feba1c */ panic!("kuna: unstructured goto to label_100feba1c");
        }
// label_100febd70:
        if v18 != 0 {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v65,v18 << 5,8);
        }
        if v68 != 0 {
          v47 = v67;
// label_100febdc8:
          v37 = *(&mut v47[1] as *mut u8);
          v46 = v37 as u64;
          if v37 != 0xff {
            v44 = *v47;
            v4._0_16_ = *((v47 as i64 + 9) as *mut [u8; 16]);
            v84 = SUB167(v4._0_16_,8);
            v83 = SUB161(v4._0_16_,7);
            v82 = SUB167(v4._0_16_,0);
            v49 = v47[3];
            v87 = ((v49 as u64) >> 0x28) as [u8; 3];
            v86 = ((v49 as u64) >> 8) as u32;
            v85 = v49 as u8;
            v41 = v28[2];
            v21 = v44;
            v81 = v37;
            if 0x7fffffffffffffff <= v41 {
              /* kuna: unstructured goto to label_100fec3f8 */ panic!("kuna: unstructured goto to label_100fec3f8");
            }
            v49 = *(*(&mut v47[4] as *mut [u8; 16]) as *mut i64);
            v40 = v47[5];
            v4._0_16_ = *(&mut v47[4] as *mut [u8; 16]);
            v28[2] = v41 + 1;
            v29 = __RINvMsk_NtCs2EvyNBZUBuT_17delta_collections12cow_hash_mapINtB6_10CowHashMapNtNtCs3D23YHuNlAj_7deltadb7history5MapIdIBU_NtNtCs4z3ic4TTpvl_5bytes5bytes5BytesNtB1d_9MapValuesNtNtB8_9allocator12ArcAllocatorEB2J_E3getB1b_ECs8hsSsqM5tuH_9delta_app(v28[0x4e],&mut v21) as *mut u64;
            if v29 == core::ptr::null_mut__ {
              v28[2] = v41;
              /* kuna: unstructured goto to label_100febdbc */ panic!("kuna: unstructured goto to label_100febdbc");
            }
            v26 = *(*v29 as *mut i64);
            *(*v29 as *mut i64) = v26 + 1;
            if 0 <= v26 {
              v25 = *v29 as *mut i64;
              v28[2] = v28[2] - 1;
              v41 = *((v48 + 0x10) as *mut u64);
              if v41 <= 0x7ffffffffffffffe {
                *((v48 + 0x10) as *mut u64) = v41 + 1;
                if *((v48 + 0x2e8) as *mut i64) != 0 {
                  if v37 != 2 { // branch-flip
                    v43 = v46 ^ (((v44 * 0x517cc1b727220a95) as u64) >> 0x3b | v44 * 0x2f9836e4e44152a0);
                    if v37 & 1 == 0 {
                      v43 = (v43 * 0x517cc1b727220a95 >> 0x3b | v43 * 0x2f9836e4e44152a0) ^ 0x14;
                      v43 = CONCAT17(v83,v82) ^ (v43 * 0x517cc1b727220a95 >> 0x3b | v43 * 0x2f9836e4e44152a0);
                      v33 = CONCAT17(v85,v84) ^ (v43 * 0x517cc1b727220a95 >> 0x3b | v43 * 0x2f9836e4e44152a0);
                      v43 = v86 as u64;
                      /* kuna: unstructured goto to label_100febf08 */ panic!("kuna: unstructured goto to label_100febf08");
                    }
                    v43 = CONCAT17(v83,v82) ^ (v43 * 0x517cc1b727220a95 >> 0x3b | v43 * 0x2f9836e4e44152a0);
                    v43 = CONCAT17(v85,v84) ^ (v43 * 0x517cc1b727220a95 >> 0x3b | v43 * 0x2f9836e4e44152a0);
                    v34 = 1;
                  }
                  else {
                    v33 = CONCAT17(v83,v82) ^ 0xa230ac173e8d4844;
                    v43 = CONCAT17(v85,v84);
// label_100febf08:
                    v34 = 0;
                    v43 ^= v33 * 0x517cc1b727220a95 >> 0x3b | v33 * 0x2f9836e4e44152a0;
                  }
                  v26 = 0;
                  v36 = *((v48 + 0x2d8) as *mut u64);
                  v38 = *((v48 + 0x2d0) as *mut i64);
                  v39 = (v43 * 0x517cc1b727220a95 >> 0x39) as u8;
                  v33 = v43 * 0x517cc1b727220a95 & v36;
                  v27 = *((v38 + v33) as *mut u64);
                  v43 = CONCAT17(-(((v27 as u64) >> 0x38) as u8 == v39),CONCAT16(-(((v27 as u64) >> 0x30) as u8 == v39),CONCAT15(-(((v27 as u64) >> 0x28) as u8 == v39),CONCAT14(-(((v27 as u64) >> 0x20) as u8 == v39),CONCAT13(-(((v27 as u64) >> 0x18) as u8 == v39),CONCAT12(-(((v27 as u64) >> 0x10) as u8 == v39),CONCAT11(-(((v27 as u64) >> 8) as u8 == v39),-(v27 as u8 == v39))))))));
                  loop {
                    v43 &= 0x8080808080808080;
                    if v43 != 0 {
                      if v37 != 2 { // branch-flip
                        if v34 {
                          loop {
                            v2 = (v43 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v43 >> 7 & 0xff00ff00ff00ff) << 8;
                            v2 = (v2 & 0xffff0000ffff0000) >> 0x10 | (v2 & 0xffff0000ffff) << 0x10;
                            v30 = v38 + (v33 + ((LZCOUNT(v2 >> 0x20 | v2 << 0x20) as u64) >> 3) & v36) * -0x40;
                            if ((*((v30 + -0x38) as *mut u8) != 2 && (v44 == *((v30 + -0x40) as *mut i64))) && ((*((v30 + -0x38) as *mut u8) == v37 && (CONCAT17(v85,v84) == *((v30 + -0x2f) as *mut i64) && CONCAT17(v83,v82) == *((v30 + -0x37) as *mut i64))))) {
                              /* kuna: unstructured goto to label_100fec090 */ panic!("kuna: unstructured goto to label_100fec090");
                            }
                            v43 = v43 - 1 & v43;
                            if !(v43 != 0) {
                              break;
                            }
                          }
                        }
                        else {
                          loop {
                            v2 = (v43 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v43 >> 7 & 0xff00ff00ff00ff) << 8;
                            v2 = (v2 & 0xffff0000ffff0000) >> 0x10 | (v2 & 0xffff0000ffff) << 0x10;
                            v30 = v38 + (v33 + ((LZCOUNT(v2 >> 0x20 | v2 << 0x20) as u64) >> 3) & v36) * -0x40;
                            if (((*((v30 + -0x38) as *mut u8) != 2 && (v44 == *((v30 + -0x40) as *mut i64))) && (*((v30 + -0x38) as *mut u8) == v37)) && (v32 = CONCAT17(v85,v84), (CONCAT17(v83,v82) == *((v30 + -0x37) as *mut i64) && v32 == *((v30 + -0x2f) as *mut u64)) && v86 == *((v30 + -0x27) as *mut u32))) {
                              /* kuna: unstructured goto to label_100fec090 */ panic!("kuna: unstructured goto to label_100fec090");
                            }
                            v43 = v43 - 1 & v43;
                            if !(v43 != 0) {
                              break;
                            }
                          }
                        }
                      }
                      else {
                        loop {
                          v2 = (v43 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v43 >> 7 & 0xff00ff00ff00ff) << 8;
                          v2 = (v2 & 0xffff0000ffff0000) >> 0x10 | (v2 & 0xffff0000ffff) << 0x10;
                          v30 = v38 + (v33 + ((LZCOUNT(v2 >> 0x20 | v2 << 0x20) as u64) >> 3) & v36) * -0x40;
                          if (*((v30 + -0x38) as *mut u8) == 0x2 && (CONCAT17(v85,v84) == *((v30 + -0x2f) as *mut i64) && CONCAT17(v83,v82) == *((v30 + -0x37) as *mut i64))) {
                            /* kuna: unstructured goto to label_100fec090 */ panic!("kuna: unstructured goto to label_100fec090");
                          }
                          v43 = v43 - 1 & v43;
                          if !(v43 != 0) {
                            break;
                          }
                        }
                      }
                    }
                    if NEON_umaxv(CONCAT17(-(((v27 as u64) >> 0x38) as u8 == 0xff),CONCAT16(-(((v27 as u64) >> 0x30) as u8 == 0xff),CONCAT15(-(((v27 as u64) >> 0x28) as u8 == 0xff),CONCAT14(-(((v27 as u64) >> 0x20) as u8 == 0xff),CONCAT13(-(((v27 as u64) >> 0x18) as u8 == 0xff),CONCAT12(-(((v27 as u64) >> 0x10) as u8 == 0xff),CONCAT11(-(((v27 as u64) >> 8) as u8 == 0xff),-(v27 as u8 == 0xff)))))))),1) & 1 != 0 {
                      break;
                    }
                    v26 += 8;
                    v33 = v33 + v26 & v36;
                    v27 = *((v38 + v33) as *mut u64);
                    v43 = CONCAT17(-(((v27 as u64) >> 0x38) as u8 == v39),CONCAT16(-(((v27 as u64) >> 0x30) as u8 == v39),CONCAT15(-(((v27 as u64) >> 0x28) as u8 == v39),CONCAT14(-(((v27 as u64) >> 0x20) as u8 == v39),CONCAT13(-(((v27 as u64) >> 0x18) as u8 == v39),CONCAT12(-(((v27 as u64) >> 0x10) as u8 == v39),CONCAT11(-(((v27 as u64) >> 8) as u8 == v39),-(v27 as u8 == v39))))))));
                  }
                }
                /* kuna: unstructured goto to label_100fec118 */ panic!("kuna: unstructured goto to label_100fec118");
              }
              /* kuna: unstructured goto to label_100fec410 */ panic!("kuna: unstructured goto to label_100fec410");
            }
            (*(SoftwareBreakpoint(1,0x100fec460) as *mut *const ()))();
            return;
          }
          /* kuna: unstructured goto to label_100fec370 */ panic!("kuna: unstructured goto to label_100fec370");
        }
// label_100fec370:
        if v19 != 0 {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v67,v19 * 0x30,8);
        }
        v48 = *v42;
        *v42 = v48 + 1;
        if 0 <= v48 {
          v47 = *(a2[3] as *mut *mut i64);
          v48 = *v47;
          *v47 = v48 + 1;
          if 0 <= v48 {
            v10._0_16_ = a2[1];
            *a0 = *a2;
            a0[1] = v10._0_16_;
            *(a0[2] as *mut *mut i64) = v42;
            *(&mut a0[2][8] as *mut *mut u64) = v24;
            *(a0[3] as *mut *mut i64) = v47;
            __RNvMsR_NtCs3D23YHuNlAj_7deltadb6clientNtB5_19TimelinePublication7publish(v28);
            return;
          }
        }
      }
      (*(SoftwareBreakpoint(1,0x100fec460) as *mut *const ()))();
      return;
    }
  }
  __RNvNtCs8Mbv00yxnRz_4core4cell22panic_already_borrowed(0x10956fda0);
// label_100fec4b4:
  __RNvNtCs8Mbv00yxnRz_4core4cell22panic_already_borrowed(0x10956fd10);
// label_100fec4c0:
  v23 = v46;
  __RNvNtCs8Mbv00yxnRz_4core6result13unwrap_failed(_fork_mapResourcerawInputSKILL_mdUsernameTag_name__deletedetachedattachedResponsefd_____1Split_Up_,8,&mut v23,0x10957bf58,0x10956fce0);
  __RNvNtCs8Mbv00yxnRz_4core4cell22panic_already_borrowed(0x10956fcf8); // return-dupe
  __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(8,v46);
// label_100febc48:
  if v28[2] != 0 {
    /* kuna: unstructured goto to label_100fec41c */ panic!("kuna: unstructured goto to label_100fec41c");
  }
  v28[2] = 0xffffffffffffffff;
  v14._8_8_ = &mut v28[3];
  v14._0_8_ = (v42[0xa8] + 0x10) as *mut i64;
  v9._8_8_ = &mut v24 as u64;
  v9._0_8_ = a1 as u64;
  v69 = 0;
  v6[8] = v81;
  v6._0_8_ = v21;
  v6._9_7_ = v82;
  v8._1_7_ = v84;
  v8[0] = v83;
  v8[8] = v85;
  v8._9_4_ = v86;
  v8._13_3_ = v87;
  v22 = &mut v42[0xa8];
  (**((*((v40 + -8) as *mut i64) + 0x38) as *mut *mut *const ()))(&mut v25,*((v40 + -0x10) as *mut u64),v6,v14);
  v32 = v96;
  v47 = v25;
  if v25 == core::ptr::null_mut__ {
    /* kuna: unstructured goto to label_100fec428 */ panic!("kuna: unstructured goto to label_100fec428");
  }
  if ((v69 != 0 && (v70 != 0)) && (v49 = v70 * 0x21 + 0x29, v49 != 0)) {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v69 + v70 * -0x20 + -0x20,v49,8);
  }
  v28[2] = v28[2] + 1;
  *((v48 + 0x10) as *mut i64) = *((v48 + 0x10) as *mut i64) + -1;
  if v28[2] != 0 {
    /* kuna: unstructured goto to label_100fec450 */ panic!("kuna: unstructured goto to label_100fec450");
  }
  v28[2] = 0xffffffffffffffff;
  v14[8] = v89;
  v14._0_8_ = v23 as *mut i64;
  v13._0_7_ = v90 as [u8; 7];
  v9._1_7_ = v92;
  v9[0] = v91;
  v9[8] = v93;
  v9._9_4_ = v94;
  v9._13_3_ = v95;
  v4._0_16_ = __RNvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB5_7HashMapNtNtCs3D23YHuNlAj_7deltadb7history10RegisterIdINtNtCshxvaOLs88l5_5alloc5boxed3BoxDNtNtBR_6client11AnyRegisterEL_EINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE6insertCs8hsSsqM5tuH_9delta_app(&mut v28[0x56],v14,v47);
  v29 = SUB168(v4._0_16_,8);
  if SUB168(v4._0_16_,0) != 0 {
    if *v29 as *mut *const () != core::ptr::null_mut__ {
      (*(*v29 as *mut *const ()))();
    }
    if v29[1] != 0 {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(SUB168(v4._0_16_,0),v29[1],v29[2]);
    }
  }
  v28[2] = v28[2] + 1;
// label_100feba1c:
  v45 = &mut v45[4];
  if v45 == &mut v65[v66 * 4] {
    /* kuna: unstructured goto to label_100febd70 */ panic!("kuna: unstructured goto to label_100febd70");
  }
  /* kuna: unstructured goto to label_100feb93c */ panic!("kuna: unstructured goto to label_100feb93c");
// label_100fec3f8:
  __RNvNtCs8Mbv00yxnRz_4core4cell30panic_already_mutably_borrowed(0x10956fcb0);
// label_100fec404:
  __RNvNtCs8Mbv00yxnRz_4core4cell30panic_already_mutably_borrowed(0x10956fd40);
// label_100fec410:
  __RNvNtCs8Mbv00yxnRz_4core4cell30panic_already_mutably_borrowed(0x10956fcc8);
// label_100fec41c:
  __RNvNtCs8Mbv00yxnRz_4core4cell22panic_already_borrowed(0x10956fd88);
  v96 = v32;
// label_100fec428:
  v6._0_8_ = v96;
  __RNvNtCs8Mbv00yxnRz_4core6result13unwrap_failed(_fork_registera_sibling_timeline_has_pending_creationreadpicker::Picker_delta_app::tag_picker::TagPickerDelegate_picker::Picker_delta_app::native_thread_view::branch_picker::BranchPickerDelegate_text_input::TextInputinspector::InspectorDelegateHandleinspector::Inspectoreditor_search_bar::SearchBareditor6::Editordelta_common::model_registry::LanguageModelRegistrydelta_common::thread_surface::ThreadSurfacedelta_app::thread_list::ThreadListdelta_app::acp_log::AcpLogWindowinspector::delta_log::DeltaLogdelta_app::auto_update::VersionStripdelta_app::cloud_session::CloudSessiondelta_app::repository_store::RepositoryStoredelta_app::workspace::WorkspaceStoredelta_app::workspace::Workspaceacp_harness::session_catalog::SessionCatalogacp_client::agent_connections::AgentConnectionsdelta_app::native_thread_view::worktree_mounts::WorktreeMountsdelta_app::app::user_session::UserSession_,0xd,v6,0x10957bf58,0x10956fd58);
// label_100fec450:
  __RNvNtCs8Mbv00yxnRz_4core4cell22panic_already_borrowed(0x10956fd70);
  (*(SoftwareBreakpoint(1,0x100fec460) as *mut *const ()))();
  return;
// label_100fec090:
  if *((v30 + -8) as *mut i64) != 0 {
    v44 = 0;
    v43 = v40 * 0x517cc1b727220a95;
    v37 = (v43 >> 0x39) as u8;
    loop {
      v43 &= *((v30 + -0x18) as *mut u64);
      v27 = *((*((v30 + -0x20) as *mut i64) + v43) as *mut u64);
      v39 = ((v27 as u64) >> 8) as u8;
      v51 = ((v27 as u64) >> 0x10) as u8;
      v52 = ((v27 as u64) >> 0x18) as u8;
      v53 = ((v27 as u64) >> 0x20) as u8;
      v54 = ((v27 as u64) >> 0x28) as u8;
      v55 = ((v27 as u64) >> 0x30) as u8;
      v56 = ((v27 as u64) >> 0x38) as u8;
      v33 = CONCAT17(-(v56 == v37),CONCAT16(-(v55 == v37),CONCAT15(-(v54 == v37),CONCAT14(-(v53 == v37),CONCAT13(-(v52 == v37),CONCAT12(-(v51 == v37),CONCAT11(-(v39 == v37),-(v27 as u8 == v37)))))))) & 0x8080808080808080;
      if v33 != 0 {
// label_100fec0c8:
        v36 = (v33 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v33 >> 7 & 0xff00ff00ff00ff) << 8;
        v36 = (v36 & 0xffff0000ffff0000) >> 0x10 | (v36 & 0xffff0000ffff) << 0x10;
        v26 = *((v30 + -0x20) as *mut i64) + (v43 + ((LZCOUNT(v36 >> 0x20 | v36 << 0x20) as u64) >> 3) & *((v30 + -0x18) as *mut u64)) * -0x20;
        if v40 != *((v26 + -0x18) as *mut i64) || v49 != *((v26 + -0x20) as *mut i64) {
          /* kuna: unstructured goto to label_100fec0ec */ panic!("kuna: unstructured goto to label_100fec0ec");
        }
        if v28[2] != 0 {
          /* kuna: unstructured goto to label_100fec4b4 */ panic!("kuna: unstructured goto to label_100fec4b4");
        }
        v28[2] = 0xffffffffffffffff;
        v14._8_8_ = &mut v28[3];
        v14._0_8_ = (v42[0xa8] + 0x10) as *mut i64;
        v9._8_8_ = &mut v24 as u64;
        v9._0_8_ = a1 as u64;
        v69 = 0;
        v22 = &mut v42[0xa8];
        (**((*((v26 + -8) as *mut i64) + 0x40) as *mut *mut *const ()))(v6,*((v26 + -0x10) as *mut u64),&mut v25,v14);
        v27 = v6._0_8_;
        v46 = v6._8_8_;
        if v6._0_8_ == 0 {
          /* kuna: unstructured goto to label_100fec4c0 */ panic!("kuna: unstructured goto to label_100fec4c0");
        }
        if ((v69 != 0 && (v70 != 0)) && (v49 = v70 * 0x21 + 0x29, v49 != 0)) {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v69 + v70 * -0x20 + -0x20,v49,8);
        }
        v28[2] = v28[2] + 1;
        *((v48 + 0x10) as *mut i64) = *((v48 + 0x10) as *mut i64) + -1;
        if v28[2] == 0 {
          v28[2] = 0xffffffffffffffff;
          v6[8] = v81;
          v6._0_8_ = v21;
          v6._9_7_ = v82;
          v8._1_7_ = v84;
          v8[0] = v83;
          v8[8] = v85;
          v8._9_4_ = v86;
          v8._13_3_ = v87;
          __RNvMNtCs3fRkGY2FHAU_9hashbrown11rustc_entryINtNtB4_3map7HashMapNtNtCs3D23YHuNlAj_7deltadb7history5MapIdINtNtNtNtCs82bWklYMk3w_3std11collections4hash3map7HashMapNtNtCs8Mbv00yxnRz_4core3any6TypeIdINtNtCshxvaOLs88l5_5alloc5boxed3BoxDNtNtNtB13_6client3map6AnyMapEL_EINtNtB2C_4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEEB4c_E11rustc_entryCs8hsSsqM5tuH_9delta_app(v14,&mut v28[0x5a],v6);
          if v14[8] != 0xff { // branch-flip
            v6._0_7_ = SUB167(v14._0_16_,9);
            v35 = *v22 as *mut i64;
            v32 = v22[1];
            v41 = v32 & v69;
            v49 = *((v35 as i64 + v41) as *mut i64);
            v43 = CONCAT17(-(v49 < 0),CONCAT16(-((((v49 as u64) >> 0x30) as u8) < b'\0'),CONCAT15(-((((v49 as u64) >> 0x28) as u8) < b'\0'),CONCAT14(-((((v49 as u64) >> 0x20) as u8) < b'\0'),CONCAT13(-((((v49 as u64) >> 0x18) as u8) < b'\0'),CONCAT12(-((((v49 as u64) >> 0x10) as u8) < b'\0'),CONCAT11(-((((v49 as u64) >> 8) as u8) < b'\0'),-((v49 as u8) < b'\0'))))))));
            if v43 == 0 {
              v49 = 8;
              loop {
                v41 = v41 + v49 & v32;
                v44 = *((v35 as i64 + v41) as *mut i64);
                v43 = CONCAT17(-(v44 < 0),CONCAT16(-((((v44 as u64) >> 0x30) as u8) < b'\0'),CONCAT15(-((((v44 as u64) >> 0x28) as u8) < b'\0'),CONCAT14(-((((v44 as u64) >> 0x20) as u8) < b'\0'),CONCAT13(-((((v44 as u64) >> 0x18) as u8) < b'\0'),CONCAT12(-((((v44 as u64) >> 0x10) as u8) < b'\0'),CONCAT11(-((((v44 as u64) >> 8) as u8) < b'\0'),-((v44 as u8) < b'\0'))))))));
                v49 += 8;
                if !(v43 == 0) {
                  break;
                }
              }
            }
            v43 = (v43 & 0xaaaaaaaaaaaaaaaa) >> 1 | (v43 & 0x5555555555555555) << 1;
            v43 = (v43 & 0xcccccccccccccccc) >> 2 | (v43 & 0x3333333333333333) << 2;
            v43 = (v43 & 0xf0f0f0f0f0f0f0f0) >> 4 | (v43 & 0xf0f0f0f0f0f0f0f) << 4;
            v43 = (v43 & 0xff00ff00ff00ff00) >> 8 | (v43 & 0xff00ff00ff00ff) << 8;
            v43 = (v43 & 0xffff0000ffff0000) >> 0x10 | (v43 & 0xffff0000ffff) << 0x10;
            v43 = v41 + ((LZCOUNT(v43 >> 0x20 | v43 << 0x20) as u64) >> 3) & v32;
            v41 = *((v35 as i64 + v43) as *mut u8) as u64;
            if b'\0' <= *((v35 as i64 + v43) as *mut u8) {
              v49 = *v35;
              v41 = CONCAT17(-(v49 < 0),CONCAT16(-((((v49 as u64) >> 0x30) as u8) < b'\0'),CONCAT15(-((((v49 as u64) >> 0x28) as u8) < b'\0'),CONCAT14(-((((v49 as u64) >> 0x20) as u8) < b'\0'),CONCAT13(-((((v49 as u64) >> 0x18) as u8) < b'\0'),CONCAT12(-((((v49 as u64) >> 0x10) as u8) < b'\0'),CONCAT11(-((((v49 as u64) >> 8) as u8) < b'\0'),-((v49 as u8) < b'\0'))))))));
              v41 = (v41 & 0xaaaaaaaaaaaaaaaa) >> 1 | (v41 & 0x5555555555555555) << 1;
              v41 = (v41 & 0xcccccccccccccccc) >> 2 | (v41 & 0x3333333333333333) << 2;
              v41 = (v41 & 0xf0f0f0f0f0f0f0f0) >> 4 | (v41 & 0xf0f0f0f0f0f0f0f) << 4;
              v41 = (v41 & 0xff00ff00ff00ff00) >> 8 | (v41 & 0xff00ff00ff00ff) << 8;
              v41 = (v41 & 0xffff0000ffff0000) >> 0x10 | (v41 & 0xffff0000ffff) << 0x10;
              v43 = (LZCOUNT(v41 >> 0x20 | v41 << 0x20) as u64) >> 3;
              v41 = *((v35 as i64 + v43) as *mut u8) as u64;
            }
            v37 = (v69 >> 0x38) as u8;
            *((v35 as i64 + v43) as *mut u8) = v37 >> 1;
            *((v35 as i64 + (v43 - 8 & v32) + 8) as *mut u8) = v37 >> 1;
            v35 = &mut v35[v43 * -8];
            v35[-8] = v14._0_8_ as i64;
            *(&mut v35[-7] as *mut u8) = v14[8];
            *((v35 as i64 + -0x37) as *mut u32) = v13._0_4_;
            *((v35 as i64 + -0x34) as *mut u32) = v13._3_4_;
            v58 = SUB168(v11,0);
            v59 = SUB168(v11,8);
            v35[-6] = v9._0_8_;
            v35[-5] = v9._8_8_;
            *(&mut v35[-4] as *mut [u8; 16]) = v10._0_16_;
            v35[-2] = v58;
            v35[-1] = v59;
            v50._0_8_ = v22[2] - (v41 & 1);
            v50._8_8_ = v22[3] + 1;
            *(&mut v22[2] as *mut [u8; 16]) = v50._0_16_;
          }
          else {
            v35 = v9._0_8_ as *mut i64;
          }
          v14._0_16_ = v4._0_16_;
          v4._0_16_ = __RNvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB5_7HashMapNtNtCs8Mbv00yxnRz_4core3any6TypeIdINtNtCshxvaOLs88l5_5alloc5boxed3BoxDNtNtNtCs3D23YHuNlAj_7deltadb6client3map6AnyMapEL_EINtNtBR_4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE6insertCs8hsSsqM5tuH_9delta_app(&mut v35[-4],v14,v27,v46);
          v29 = SUB168(v4._0_16_,8);
          if SUB168(v4._0_16_,0) != 0 {
            if *v29 as *mut *const () != core::ptr::null_mut__ {
              (*(*v29 as *mut *const ()))();
            }
            if v29[1] != 0 {
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(SUB168(v4._0_16_,0),v29[1],v29[2]);
            }
          }
          v28[2] = v28[2] + 1;
          v49 = *v25;
          *v25 = v49 + -1;
          LORelease();
          v32 = v46;
          /* kuna: unstructured goto to label_100fec324 */ panic!("kuna: unstructured goto to label_100fec324");
        }
        __RNvNtCs8Mbv00yxnRz_4core4cell22panic_already_borrowed(0x10956fcf8);
        __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(8,v46);
      }
// label_100fec0f8:
      if NEON_umaxv(CONCAT17(-(v56 == 0xff),CONCAT16(-(v55 == 0xff),CONCAT15(-(v54 == 0xff),CONCAT14(-(v53 == 0xff),CONCAT13(-(v52 == 0xff),CONCAT12(-(v51 == 0xff),CONCAT11(-(v39 == 0xff),-(v27 as u8 == 0xff)))))))),1) & 1 != 0 {
        break;
      }
      v44 += 8;
      v43 += v44;
    }
  }
// label_100fec118:
  *((v48 + 0x10) as *mut u64) = v41;
  v49 = *v25;
  *v25 = v49 + -1;
  LORelease();
// label_100fec324:
  if v49 == 1 {
    DataMemoryBarrier(2,1);
    __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map14CowHashMapNodeNtNtCs4z3ic4TTpvl_5bytes5bytes5BytesNtNtCs3D23YHuNlAj_7deltadb7history9MapValuesNtNtBL_9allocator12ArcAllocatorEE9drop_slowB2q_(&mut v25);
  }
// label_100febdbc:
  v47 = &mut v47[6];
  if v47 == &mut v67[v68 * 6] {
    /* kuna: unstructured goto to label_100fec370 */ panic!("kuna: unstructured goto to label_100fec370");
  }
  /* kuna: unstructured goto to label_100febdc8 */ panic!("kuna: unstructured goto to label_100febdc8");
// label_100fec0ec:
  v33 = v33 - 1 & v33;
  if v33 == 0 {
    /* kuna: unstructured goto to label_100fec0f8 */ panic!("kuna: unstructured goto to label_100fec0f8");
  }
  /* kuna: unstructured goto to label_100fec0c8 */ panic!("kuna: unstructured goto to label_100fec0c8");
}