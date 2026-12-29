// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <delta_common::chat_mode::ChatDraftPresentation>::new
// Address: 0x10396e408; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMs_NtCs5yj3heXl1W2_12delta_common9chat_modeNtB4_21ChatDraftPresentation3new(mut a0: *mut struct_48, mut a1: u64, mut a2: u64, mut a3: *mut (), mut a4: u64, mut a5: *mut ()) // return-dupe x2
{
  let mut v1: u32; // stack - 0x1c5 | w8
  let mut v2: u64; // tmp
  let mut v3: [u8; 16]; // q0 | stack - 0x1c0 | stack - 0x250 | stack - 0x2a0 | stack - 0x2e8 | stack - 0x2f0 | stack - 0x308 | stack - 0x310 | x0 | x8
  let mut v4: [u8; 16]; // q0 | stack - 0x185 | stack - 0x193 | stack - 0x198 | stack - 0x199 | stack - 0x19d | stack - 0x19f | stack - 0x1a0 | stack - 0x1b8 | stack - 0x1c0 | stack - 0x249 | stack - 0x24d | stack - 0x24f | stack - 0x250 | w10 | w8
  let mut v5: *mut [u8; 16]; // stack - 0x358 | x0 | x26
  let mut v6: [u8; 16]; // d2 | q2 | q5 | stack - 0x168 | stack - 0x170
  let mut v7: [u8; 16]; // d1 | q1 | q2 | stack - 0x158 | stack - 0x160
  let mut v8: [u8; 16]; // d2 | q2 | q3 | stack - 0x148 | stack - 0x150
  let mut v9: [u8; 16]; // d1 | q1 | stack - 0x138 | stack - 0x140
  let mut v10: [u8; 16]; // d2 | q2 | q6 | stack - 0x108 | stack - 0x110
  let mut v11: [u8; 16]; // d1 | q1 | q4 | stack - 0x88 | stack - 0x90
  let mut v12: u8; // stack - 0x335 | w8
  let mut v13: u8; // stack - 0x250
  let mut v14: u8; // stack - 0x1a0 | stack - 0x1c0 | stack - 0x250 | w10 | w8
  let mut v15: u8; // stack - 0x2a0 | w8
  let mut v16: i64; // stack - 0x238 | x9
  let mut v17: [i64; 3]; // stack - 0x220
  let mut v18: [*mut i64; 2]; // stack - 0x1f0 | x8
  let mut v19: [*mut i64; 3]; // stack - 0x1e0 | x8
  let mut v20: i64; // stack - 0x310 | x8
  let mut v21: u8; // stack - 0x1a0 | stack - 0x1c0 | stack - 0x250 | w10
  let mut v22: [u8; 24]; // q0 | stack - 0x270 | stack - 0x280 | x10 | x11 | x8 | x9
  let mut v23: i64; // d0 | ram 0x109754c50 | stack - 0x2c0 | x9
  let mut v24: i64; // d0 | ram 0x109754c50 | stack - 0x2e0 | x9
  let mut v25: *mut i64; // stack - 0x258 | x0 | x8
  let mut v26: *mut i64; // stack - 0x188 | stack - 0x1c8 | stack - 0x258 | w8 | x0 | x8
  let mut v27: [u8; 7]; // stack - 0x248
  let mut v28: i64; // stack - 0x2f8 | x21 | x8
  let mut v29: [u8; 5]; // stack - 0x198 | stack - 0x1b8
  let mut v30: [u8; 17]; // stack - 0x71
  let mut v31: *mut i64; // stack - 0x318 | x0 | x12 | x8
  let mut v32: *mut i64; // stack - 0x320 | x0 | x8
  let mut v33: bool; // tmpzr | zr
  let mut v34: i32; // w0
  let mut v35: u64; // stack - 0x248 | x0 | x11 | x27
  let mut v36: u64; // stack - 0x240 | stack - 0x368 | x0 | x1 | x10 | x11 | x14 | x21 | x9
  let mut v37: *mut struct_49; // x0
  let mut v38: *mut i64; // stack - 0x188 | stack - 0x248 | stack - 0x250 | stack - 0x258 | stack - 0x368 | stack - 0x370 | x0 | x10 | x11 | x12 | x21 | x8 | x9
  let mut v39: *mut u8; // x8
  let mut v40: i64; // d0 | stack - 0x250 | stack - 0x2e8 | stack - 0x300 | tmp_ldxn | x21 | x8
  let mut v41: *mut i64; // stack - 0x370 | x12 | x8 | x9
  let mut v42: *mut i64; // x8
  let mut v43: u8; // w9
  let mut v44: *mut i64; // x10
  let mut v45: *mut i64; // x10
  let mut v46: *mut i64; // x10
  let mut v47: *mut i64; // x10
  let mut v48: *mut i64; // x10
  let mut v49: *mut i64; // x10
  let mut v50: *mut i64; // x10
  let mut v51: *mut i64; // x10
  let mut v52: *mut i64; // x10
  let mut v53: *mut i64; // x10
  let mut v54: *mut i64; // x10
  let mut v55: *mut i64; // x10
  let mut v56: *mut i64; // x10
  let mut v57: *mut i64; // x10
  let mut v58: *mut i64; // x10
  let mut v59: *mut i64; // x10
  let mut v60: *mut i64; // x10
  let mut v61: u64; // stack - 0x240 | stack - 0x368 | x0 | x1 | x10 | x11 | x21 | x9
  let mut v62: *mut i64; // x10
  let mut v63: *mut i64; // x10
  let mut v64: *mut i64; // x10
  let mut v65: u64; // x13
  let mut v66: u8; // b0 | d0 | h0 | s0 | stack - 0x1a0 | stack - 0x1c0 | stack - 0x250 | w10 | w14
  let mut v67: i64; // x15 | x8
  let mut v68: *mut u64; // stack - 0x1c0 | x22 | x24 | x25
  let mut v69: i64; // stack - 0x350 | tmp_ldxn | x1 | x22 | x24 | x8 | x9
  let mut v70: *mut u64; // x22 | x25
  let mut v71: i64; // x12 | x26
  let mut v72: *mut [u8; 16]; // stack - 0x358 | x0 | x26
  let mut v73: i64; // d0 | stack - 0x2f8 | stack - 0x360 | tmp_ldxn | x21 | x27 | x8
  let mut v74: [u8; 16]; // q0
  let mut v75: [u8; 16]; // d1 | q1
  let mut v76: u64; // d1 | stack - 0x1a0
  let mut v77: *mut i64; // stack - 0x248 | stack - 0x368 | stack - 0x370 | x10 | x12 | x21 | x9
  let mut v78: u64; // stack - 0x240 | stack - 0x368 | x1 | x10 | x11 | x21 | x8 | x9
  let mut v79: *mut i64; // stack - 0x334 | x8
  let mut v80: i64; // stack - 0x32c | x9
  let mut v81: i64; // stack - 0x308 | x8
  let mut v82: i64; // stack - 0x240 | stack - 0x300 | x21 | x8 | x9
  let mut v83: i64; // stack - 0x2f0 | x0 | x8
  let mut v84: i64; // stack - 0x2e8 | x21 | x8
  let mut v85: i64; // q0 | ram 0x109754c58 | stack - 0x2d8 | x9
  let mut v86: [u8; 16]; // q1 | ram 0x109754c60 | stack - 0x2d0
  let mut v87: i64; // q0 | ram 0x109754c58 | stack - 0x2b8 | x9
  let mut v88: [u8; 16]; // q1 | ram 0x109754c60 | stack - 0x2b0
  let mut v89: [u8; 7]; // stack - 0x29f
  let mut v90: u8; // stack - 0x298
  let mut v91: u32; // stack - 0x297
  let mut v92: u32; // stack - 0x293
  let mut v93: u32; // stack - 0x28f
  let mut v94: [u8; 16]; // q0 | stack - 0x19f | stack - 0x250 | stack - 0x270 | stack - 0x280
  let mut v95: u16; // stack - 0x24f
  let mut v96: u32; // stack - 0x24d | w8
  let mut v97: u8; // stack - 0x249
  let mut v98: u8; // stack - 0x241
  let mut v99: [u8; 7]; // stack - 0x240
  let mut v100: u8; // stack - 0x239
  let mut v101: u64; // stack - 0x230 | x9
  let mut v102: *mut u8; // stack - 0x228 | x8
  let mut v103: i64; // stack - 0x208 | x1
  let mut v104: u64; // stack - 0x200
  let mut v105: u32; // stack - 0x188 | stack - 0x1c8 | w8 | w9
  let mut v106: [u8; 3]; // stack - 0x1c4
  let mut v107: [u8; 7]; // stack - 0x1bf
  let mut v108: [u8; 3]; // stack - 0x193 | stack - 0x1b3
  let mut v109: [u8; 5]; // stack - 0x1b0
  let mut v110: [u8; 3]; // stack - 0x18b | stack - 0x1ab
  let mut v111: u16; // stack - 0x19f | stack - 0x24f
  let mut v112: u32; // stack - 0x185 | stack - 0x19d | stack - 0x24d | w8
  let mut v113: u8; // stack - 0x199 | stack - 0x249
  let mut v114: [u8; 5]; // stack - 0x198 | stack - 0x1b8
  let mut v115: u32; // stack - 0x193 | stack - 0x1b3
  let mut v116: u32; // stack - 0x18f
  let mut v117: [u8; 3]; // stack - 0x18b | stack - 0x1ab
  let mut v118: u64; // d1 | d2 | stack - 0x180
  let mut v119: u64; // q1 | q2 | stack - 0x178
  let mut v120: u64; // d2 | stack - 0x170
  let mut v121: u64; // q2 | stack - 0x168
  let mut v122: u64; // d1 | stack - 0x160
  let mut v123: u64; // q1 | stack - 0x158
  let mut v124: u64; // d2 | stack - 0x150
  let mut v125: u64; // q2 | stack - 0x148
  let mut v126: u64; // d1 | stack - 0x140
  let mut v127: u64; // q1 | stack - 0x138
  let mut v128: u64; // d2 | d3 | stack - 0x130
  let mut v129: u64; // q2 | q3 | stack - 0x128
  let mut v130: u64; // d1 | d5 | stack - 0x120
  let mut v131: u64; // q1 | q5 | stack - 0x118
  let mut v132: u64; // d2 | stack - 0x110
  let mut v133: u64; // q2 | stack - 0x108
  let mut v134: u64; // d2 | stack - 0x100
  let mut v135: u64; // q2 | stack - 0xf8
  let mut v136: u64; // d1 | d3 | stack - 0xf0
  let mut v137: u64; // q1 | q3 | stack - 0xe8
  let mut v138: u64; // d2 | d5 | stack - 0xe0
  let mut v139: u64; // q2 | q5 | stack - 0xd8
  let mut v140: u64; // d1 | d6 | stack - 0xd0
  let mut v141: u64; // q1 | q6 | stack - 0xc8
  let mut v142: u64; // d1 | d2 | stack - 0xc0
  let mut v143: u64; // q1 | q2 | stack - 0xb8
  let mut v144: u64; // d1 | d2 | stack - 0xb0
  let mut v145: u64; // q1 | q2 | stack - 0xa8
  let mut v146: u64; // d2 | d3 | stack - 0xa0
  let mut v147: u64; // q2 | q3 | stack - 0x98
  let mut v148: u64; // d1 | stack - 0x90
  let mut v149: u64; // q1 | stack - 0x88
  
  __RNvMsF_Csd3o7nXBhynO_6threadNtB5_6Thread8actor_id(&mut v12,a1);
  v32 = __RNvMNtCsd3o7nXBhynO_6thread11actor_cacheNtB2_10ActorCache12current_user(a4) as *mut i64;
  if v32 == core::ptr::null_mut__ {
    if v12 != 1 { // branch-flip
      v32 = core::ptr::null_mut__;
    }
    else {
      v98 = ((v80 as u64) >> 0x38) as u8;
      v27 = v80 as [u8; 7];
      v97 = ((v79 as u64) >> 0x38) as u8;
      v96 = ((v79 as u64) >> 0x18) as u32;
      v95 = ((v79 as u64) >> 8) as u16;
      v13 = v79 as u8;
      v32 = __RNvMNtCsd3o7nXBhynO_6thread11actor_cacheNtB2_10ActorCache3get(a4,&mut v13) as *mut i64;
    }
  }
  v31 = __RNvMs3_NtCs5msrwDcjMdD_5watch8snapshotINtB5_8ReceiverINtNtNtNtCs82bWklYMk3w_3std11collections4hash3set7HashSetNtNtCs3D23YHuNlAj_7deltadb5delta9ActorUuidINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEEE8snapshotCs5yj3heXl1W2_12delta_common(a5 as i64 + 0x470) as *mut i64;
  v20 = 0;
  v81 = 8;
  v82 = 0;
  v28 = 0;
  v83 = 8;
  v84 = 0;
  v24 = dat_109754c50;
  v85 = dat_109754c58;
  v86._0_16_ = dat_109754c60;
  v23 = dat_109754c50;
  v87 = dat_109754c58;
  v68 = *((a3 as i64 + 0x20) as *mut *mut u64);
  v69 = *((a3 as i64 + 0x28) as *mut i64);
  v70 = &mut v68[v69 * 0x27];
  v88._0_16_ = dat_109754c60;
  v38 = v44; // branch-flip
  if v69 != 0 {
    loop {
      v3._0_16_ = *(&mut v68[0x24] as *mut [u8; 16]);
      v91 = SUB164(v3._0_16_,9);
      v90 = SUB161(v3._0_16_,8);
      v89 = SUB167(v3._0_16_,1);
      v15 = SUB161(v3._0_16_,0);
      v93 = ((*((v68 as i64 + 0x12d) as *mut u64) as u64) >> 0x20) as u32;
      v92 = *((v68 as i64 + 0x12d) as *mut u64) as u32;
      if v15 & 1 != 0 {
        __RNvMsF_Csd3o7nXBhynO_6threadNtB5_6Thread20agent_actor_metadata(&mut v13,a1,&mut v15);
        v38 = v45;
        if CONCAT17(v97,CONCAT43(v96,CONCAT21(v95,v13))) != -2 { // branch-flip
          if v103 != -1 && v103 != 0 {
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v104,v103,1);
            v38 = v47;
          }
          if v18[0] != core::ptr::null_mut__ {
            v73 = *v18[0];
            *v18[0] = v73 + -1;
            LORelease();
            if v73 == 1 {
              DataMemoryBarrier(2,1);
              __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcShE9drop_slowCs4AvsSZ4hCRs_14regex_automata(v18);
              v38 = v48;
            }
            v73 = *v19[0];
            *v19[0] = v73 + -1;
            LORelease();
            if v73 == 1 {
              DataMemoryBarrier(2,1);
              __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcShE9drop_slowCs4AvsSZ4hCRs_14regex_automata(v19);
              v38 = v49;
            }
          }
          if CONCAT17(v97,CONCAT43(v96,CONCAT21(v95,v13))) != -1 {
            __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsd3o7nXBhynO_6thread7harness13AgentIdentityECs5yj3heXl1W2_12delta_common(&mut v13);
            v38 = v50;
          }
        }
        else if *((v68 as i64 + 0x135) as *mut u8) & 1 == 0 {
          __RNvMs8_NtCsd3o7nXBhynO_6thread16transcript_indexNtB5_14ThreadSnapshot17message_enclosure(&mut v13,a2,v68);
          v33 = v13 & 1 == 0;
          v38 = &mut v16;
          if v33 {
            v38 = &mut v68[0x20];
          }
          v73 = *v38;
          v38 = v17;
          if v33 {
            v38 = &mut v68[0x21];
          }
          v71 = *v38;
          v35 = __RNvNtCs5yj3heXl1W2_12delta_common9chat_mode19is_peer_human_draft(a1,v68);
          v40 = v82;
          v38 = v46;
          if v35 & 1 != 0 {
            if (v82 != 0 && (v67 = v81 + v82 * 0x10, *((v67 + -8) as *mut i64) == v73)) {
              *((v67 + -8) as *mut i64) = v71;
            }
            else {
              if v82 == v20 {
                __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtNtCs8Mbv00yxnRz_4core3ops5range5RangejEE8grow_oneCs4Xl2xw3ZkfK_11zeta_prompt(&mut v20);
                v38 = v51;
              }
              v41 = (v81 + v40 * 0x10) as *mut i64;
              *v41 = v73;
              v41[1] = v71;
              v82 = v40 + 1;
            }
          }
          if (v68[0x21] as u64) > (v68[0x20] as u64) {
            v107 = ((v68 as u64) >> 8) as [u8; 7];
            v14 = v68 as u8;
            v38 = *((a5 as i64 + 0x450) as *mut *mut i64);
            v16 = v38 as i64 + *((a5 as i64 + 0x458) as *mut i64) + 1;
            v73 = *v38;
            v35 = CONCAT17(-(0 <= v73),CONCAT16(-(b'\0' <= (((v73 as u64) >> 0x30) as u8)),CONCAT15(-(b'\0' <= (((v73 as u64) >> 0x28) as u8)),CONCAT14(-(b'\0' <= (((v73 as u64) >> 0x20) as u8)),CONCAT13(-(b'\0' <= (((v73 as u64) >> 0x18) as u8)),CONCAT12(-(b'\0' <= (((v73 as u64) >> 0x10) as u8)),CONCAT11(-(b'\0' <= (((v73 as u64) >> 8) as u8)),-(b'\0' <= (v73 as u8))))))))) & 0x8080808080808080;
            v97 = ((v38 as u64) >> 0x38) as u8;
            v96 = ((v38 as u64) >> 0x18) as u32;
            v95 = ((v38 as u64) >> 8) as u16;
            v13 = v38 as u8;
            v98 = (v35 >> 0x38) as u8;
            v27 = v35 as [u8; 7];
            v100 = ((&mut v38[1] as u64) >> 0x38) as u8;
            v99 = SUB87(&mut v38[1],0);
            v101 = *((a5 as i64 + 0x468) as *mut u64);
            v102 = &mut v14;
            __RNvXNtNtCshxvaOLs88l5_5alloc3vec21spec_from_iter_nestedINtB4_3VecNtNtCs3D23YHuNlAj_7deltadb5delta9ActorUuidEINtB2_18SpecFromIterNestedB11_INtNtNtNtCs8Mbv00yxnRz_4core4iter8adapters10filter_map9FilterMapINtNtNtNtCs82bWklYMk3w_3std11collections4hash3map4IterB11_NtNtCs5yj3heXl1W2_12delta_common9chat_mode19DraftTypingActivityENCNvMB4c_NtB4c_14TypingActivity24actors_typing_in_message0EE9from_iterB4e_(&mut v21,&mut v13);
            v5 = CONCAT35(v115 as [u8; 3],v114) as *mut [u8; 16];
            v35 = CONCAT35(v117,CONCAT41(v116,v115._3_1_));
            if 2 <= v35 {
              if 0x15 <= v35 { // branch-flip
                __RINvNtNtNtCs8Mbv00yxnRz_4core5slice4sort8unstable7ipnsortNtNtCs3D23YHuNlAj_7deltadb5delta9ActorUuidNvYBT_NtNtB8_3cmp10PartialOrd2ltECsd3o7nXBhynO_6thread(v5,v35,v30);
              }
              else {
                __RINvNtNtNtNtCs8Mbv00yxnRz_4core5slice4sort6shared9smallsort25insertion_sort_shift_leftNtCs4f27QHmVCtk_11comment_set9CommentIdNvYB1m_NtNtBa_3cmp10PartialOrd2ltECs5yj3heXl1W2_12delta_common(v5,v35,1,v30);
              }
              v73 = CONCAT17(v113,CONCAT43(v112,CONCAT21(v111,v21)));
// label_10396e6d4:
              v72 = v5;
// label_10396e730:
              v94._0_16_ = *v72;
              v22._0_16_ = v94._0_16_;
              v25 = __RNvMNtCsd3o7nXBhynO_6thread11actor_cacheNtB2_10ActorCache3get(a4,v22) as *mut i64;
              if v12 & 1 != 0 { // branch-flip
                v38 = v22._0_8_ as *mut i64;
                if v22._8_8_ != v80 || v22._0_8_ as *mut i64 != v79 {
                  /* kuna: unstructured goto to label_10396e768 */ panic!("kuna: unstructured goto to label_10396e768");
                }
              }
              else {
// label_10396e768:
                if ((v25 == core::ptr::null_mut__ || (v32 == core::ptr::null_mut__)) || (v38 = v25[2] as *mut i64, v32[3] != v25[3] || v32[2] as *mut i64 != v38)) {
                  v115 = SUB164(v94._0_16_,0xc);
                  v114 = SUB165(v94._0_16_,7);
                  v113 = SUB161(v94._0_16_,6);
                  v112 = SUB164(v94._0_16_,2);
                  v111 = SUB162(v94._0_16_,0);
                  v21 = 1;
                  __RNvMsF_Csd3o7nXBhynO_6threadNtB5_6Thread20agent_actor_metadata(&mut v13,a1,&mut v21);
                  v38 = v53;
                  if CONCAT17(v97,CONCAT43(v96,CONCAT21(v95,v13))) != -2 { // branch-flip
                    if (v103 != -1 && (v103 != 0)) {
                      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v104,v103,1);
                      v38 = v54;
                    }
                    if v18[0] != core::ptr::null_mut__ {
                      v40 = *v18[0];
                      *v18[0] = v40 + -1;
                      LORelease();
                      if v40 == 1 {
                        DataMemoryBarrier(2,1);
                        __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcShE9drop_slowCs4AvsSZ4hCRs_14regex_automata(v18);
                        v38 = v55;
                      }
                      v40 = *v19[0];
                      *v19[0] = v40 + -1;
                      LORelease();
                      if v40 == 1 {
                        DataMemoryBarrier(2,1);
                        __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcShE9drop_slowCs4AvsSZ4hCRs_14regex_automata(v19);
                        v38 = v56;
                      }
                    }
                    if CONCAT17(v97,CONCAT43(v96,CONCAT21(v95,v13))) != -1 {
                      __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsd3o7nXBhynO_6thread7harness13AgentIdentityECs5yj3heXl1W2_12delta_common(&mut v13);
                      v38 = v57;
                    }
                  }
                  else if v31[5] != 0 {
                    v40 = 0;
                    v65 = (v22._8_8_ ^ (((v22._0_8_ * 0x517cc1b727220a95) as u64) >> 0x3b | v22._0_8_ * 0x2f9836e4e44152a0)) * 0x517cc1b727220a95;
                    v71 = v31[2];
                    v61 = v31[3];
                    v66 = (v65 >> 0x39) as u8;
                    v65 &= v61;
                    v75._0_8_ = *((v71 + v65) as *mut u64);
                    v75._8_8_ = 0;
                    v36 = CONCAT17(-((v75._0_8_ >> 0x38) as u8 == v66),CONCAT16(-((v75._0_8_ >> 0x30) as u8 == v66),CONCAT15(-((v75._0_8_ >> 0x28) as u8 == v66),CONCAT14(-((v75._0_8_ >> 0x20) as u8 == v66),CONCAT13(-((v75._0_8_ >> 0x18) as u8 == v66),CONCAT12(-((v75._0_8_ >> 0x10) as u8 == v66),CONCAT11(-((v75._0_8_ >> 8) as u8 == v66),-(v75._0_8_ as u8 == v66)))))))) & 0x8080808080808080;
// label_10396e7f8:
                    if v36 == 0 {
                      v38 = v22._8_8_ as *mut i64;
                      if NEON_umaxv(CONCAT17(-(SUB161(v75._0_16_,7) == 0xff),CONCAT16(-(SUB161(v75._0_16_,6) == 0xff),CONCAT15(-(SUB161(v75._0_16_,5) == 0xff),CONCAT14(-(SUB161(v75._0_16_,4) == 0xff),CONCAT13(-(SUB161(v75._0_16_,3) == 0xff),CONCAT12(-(SUB161(v75._0_16_,2) == 0xff),CONCAT11(-(SUB161(v75._0_16_,1) == 0xff),-(SUB161(v75._0_16_,0) == 0xff)))))))),1) & 1 == 0 {
                        v40 += 8;
                        v65 = v65 + v40 & v61;
                        v75._0_8_ = *((v71 + v65) as *mut u64);
                        v75._8_8_ = 0;
                        v36 = CONCAT17(-((v75._0_8_ >> 0x38) as u8 == v66),CONCAT16(-((v75._0_8_ >> 0x30) as u8 == v66),CONCAT15(-((v75._0_8_ >> 0x28) as u8 == v66),CONCAT14(-((v75._0_8_ >> 0x20) as u8 == v66),CONCAT13(-((v75._0_8_ >> 0x18) as u8 == v66),CONCAT12(-((v75._0_8_ >> 0x10) as u8 == v66),CONCAT11(-((v75._0_8_ >> 8) as u8 == v66),-(v75._0_8_ as u8 == v66)))))))) & 0x8080808080808080;
                        /* kuna: unstructured goto to label_10396e7f8 */ panic!("kuna: unstructured goto to label_10396e7f8");
                      }
                      /* kuna: unstructured goto to label_10396e914 */ panic!("kuna: unstructured goto to label_10396e914");
                    }
                    v2 = (v36 >> 7 & 0xff00ff00ff00ff00) >> 8 | (v36 >> 7 & 0xff00ff00ff00ff) << 8;
                    v2 = (v2 & 0xffff0000ffff0000) >> 0x10 | (v2 & 0xffff0000ffff) << 0x10;
                    v67 = v71 + (v65 + ((LZCOUNT(v2 >> 0x20 | v2 << 0x20) as u64) >> 3) & v61) * -0x10;
                    if v22._8_8_ as *mut i64 != *((v67 + -8) as *mut *mut i64) || v22._0_8_ != *((v67 + -0x10) as *mut i64) {
                      v36 = v36 - 1 & v36;
                      /* kuna: unstructured goto to label_10396e7f8 */ panic!("kuna: unstructured goto to label_10396e7f8");
                    }
                    v98 = SUB161(v94._0_16_,0xf);
                    v27 = SUB167(v94._0_16_,8);
                    v97 = SUB161(v94._0_16_,7);
                    v96 = SUB164(v94._0_16_,3);
                    v95 = SUB162(v94._0_16_,1);
                    v13 = SUB161(v94._0_16_,0);
                    v36 = __RNvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB5_7HashMapNtNtCs3D23YHuNlAj_7deltadb5delta9ActorUuiduINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE6insertCs5yj3heXl1W2_12delta_common(&mut v23,&mut v13);
                    v38 = v58;
                    if v36 & 1 != 0 {
                      /* kuna: unstructured goto to label_10396e914 */ panic!("kuna: unstructured goto to label_10396e914");
                    }
                    if v25 == core::ptr::null_mut__ {
// label_10396e9d0:
                      v14 = 0xff;
// label_10396e9d8:
                      if v15 & 1 != 0 {
                        if ((v22._8_8_ == CONCAT44(v92,v91) && v22._0_8_ == CONCAT17(v90,v89) && (v37 = __RNvMs8_NtCsd3o7nXBhynO_6thread16transcript_indexNtB5_14ThreadSnapshot14source_segment(a2,v68) as *mut struct_49, v37 != core::ptr::null_mut__)) && (((*v37).field_0x0 == 0x1c && (v38 = (*v37).field_0x108, v38 != core::ptr::null_mut__)))) {
                          v78 = (*v37).field_0x110;
                          v40 = *v38;
                          *v38 = v40 + 1;
                          if v40 < 0 {
                            (*(SoftwareBreakpoint(1,0x10396eef8) as *mut *const ()))(); // jump-as-call, return-dupe
                            return;
                          }
                          if v78 <= 0x17 {
                            v97 = 0;
                            v96 = 0;
                            v95 = 0;
                            v13 = 0;
                            v27 = 0;
                            v99 = 0;
                            v98 = 0;
                            memcpy(&mut v13,&mut v38[2],v78);
                            v111 = v95;
                            v21 = v13;
                            v112 = v96;
                            v41 = CONCAT71(v27,v97) as *mut i64;
                            v36 = v78;
                            v61 = CONCAT71(v99,v98);
                            /* kuna: unstructured goto to label_10396ea74 */ panic!("kuna: unstructured goto to label_10396ea74");
                          }
                          if 0xa1 <= v78 {
                            /* kuna: unstructured goto to label_10396eb68 */ panic!("kuna: unstructured goto to label_10396eb68");
                          }
                          v36 = 0;
                          v61 = v78;
                          if 0x20 <= v78 {
                            v61 = 0x20;
                          }
                          /* kuna: unstructured goto to label_10396eb10 */ panic!("kuna: unstructured goto to label_10396eb10");
                        }
                      }
                      v66 = 0xff;
                      /* kuna: unstructured goto to label_10396eac8 */ panic!("kuna: unstructured goto to label_10396eac8");
                    }
                    v36 = __RNvMs1_NtCs3fRkGY2FHAU_9hashbrown3mapINtB5_7HashMapNtCsa65VZgGohNJ_7user_id6UserIduINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEE6insertCs5yj3heXl1W2_12delta_common(&mut v24,v25[2],v25[3]);
                    v38 = v59;
                    if v36 & 1 == 0 {
                      if v25 == core::ptr::null_mut__ {
                        /* kuna: unstructured goto to label_10396e9d0 */ panic!("kuna: unstructured goto to label_10396e9d0");
                      }
                      v26 = v25;
                      v38 = &mut v25[4];
                      if *(v38 as *mut u8) != 0x19 { // branch-flip
                        v40 = *v38;
                        v97 = ((v40 as u64) >> 0x38) as u8;
                        v96 = ((v40 as u64) >> 0x18) as u32;
                        v95 = ((v40 as u64) >> 8) as u16;
                        v13 = v40 as u8;
                        v98 = ((v25[5] as u64) >> 0x38) as u8;
                        v27 = v25[5] as [u8; 7];
                        v100 = ((v25[6] as u64) >> 0x38) as u8;
                        v99 = v25[6] as [u8; 7];
                        v38 = v25;
                      }
                      else {
                        __RNvNvXs_CskHCSF5ZmGcm_8smol_strNtB6_7SmolStrNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone10cold_clone(&mut v13,v38);
                        v38 = v26;
                      }
                      v115._0_3_ = CONCAT12(v98,((v27 as [u8; 7]) >> 0x28) as i16);
                      v114 = v27 as [u8; 5];
                      v113 = v97;
                      v112 = v96;
                      v111 = v95;
                      v21 = v13;
                      v117 = (CONCAT17(v100,v99) >> 0x28) as [u8; 3];
                      v116 = ((v99 as [u8; 7]) >> 8) as u32;
                      v115._3_1_ = v99 as u8;
                      v40 = *v38;
                      *v38 = v40 + -1;
                      LORelease();
                      if v40 == 1 {
                        DataMemoryBarrier(2,1);
                        __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtCsd3o7nXBhynO_6thread4user4UserE9drop_slowBK_(&mut v26);
                      }
                      v108 = v115 as [u8; 3];
                      v29 = v114;
                      v107 = (CONCAT17(v113,CONCAT43(v112,CONCAT21(v111,v21))) >> 8) as [u8; 7];
                      v14 = v21;
                      v109 = CONCAT41(v116,v115._3_1_);
                      v110 = v117;
                      if v21 != 0xff {
                        v1 = *((((&mut v14 as u64 | 1) as *mut u32) as i64 + 3) as *mut u32);
                        v106 = ((v1 as u32) >> 8) as [u8; 3];
                        v105._0_3_ = *((&mut v14 as u64 | 1) as *mut u32) as [u8; 3];
                        v105._3_1_ = v1 as u8;
                        v78 = CONCAT35(v117,v109);
                        v77 = CONCAT35(v115 as [u8; 3],v114) as *mut i64;
                        v66 = v21;
                        /* kuna: unstructured goto to label_10396eac8 */ panic!("kuna: unstructured goto to label_10396eac8");
                      }
                      /* kuna: unstructured goto to label_10396e9d8 */ panic!("kuna: unstructured goto to label_10396e9d8");
                    }
                  }
                }
              }
// label_10396e914:
              if v25 != core::ptr::null_mut__ {
                v40 = *v25;
                *v25 = v40 + -1;
                LORelease();
                if v40 == 1 {
                  DataMemoryBarrier(2,1);
                  __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtCsd3o7nXBhynO_6thread4user4UserE9drop_slowBK_(&mut v25);
                  v38 = v60;
                }
              }
              /* kuna: unstructured goto to label_10396e724 */ panic!("kuna: unstructured goto to label_10396e724");
            }
            v73 = CONCAT17(v113,CONCAT43(v112,CONCAT21(v111,v21)));
            v38 = v52;
            if v35 != 0 {
              /* kuna: unstructured goto to label_10396e6d4 */ panic!("kuna: unstructured goto to label_10396e6d4");
            }
// label_10396ec20:
            if v73 != 0 {
              __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v5,v73 << 4,1);
              v38 = v62;
            }
          }
        }
      }
      v68 = &mut v68[0x27];
      if !(v68 != v70) {
        break;
      }
    }
    v3._8_8_ = v81;
    v3._0_8_ = v20;
    v98 = ((v81 as u64) >> 0x38) as u8;
    v27 = v81 as [u8; 7];
    v97 = ((v20 as u64) >> 0x38) as u8;
    v96 = ((v20 as u64) >> 0x18) as u32;
    v95 = ((v20 as u64) >> 8) as u16;
    v13 = v20 as u8;
    v100 = ((v82 as u64) >> 0x38) as u8;
    v99 = v82 as [u8; 7];
    if v84 != 0 { // branch-flip
      v3._8_8_ = v84;
      v3._0_8_ = v83;
      v92._0_3_ = ((v84 as u64) >> 0x28) as [u8; 3];
      v91 = ((v84 as u64) >> 8) as u32;
      v90 = v84 as u8;
      v89 = ((v83 as u64) >> 8) as [u8; 7];
      v15 = v83 as u8;
      v73 = v28;
    }
    else {
      if v28 != 0 {
        v3._0_16_ = __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v83,v28 * 0x18,8);
        v38 = v63;
      }
      v73 = -1;
    }
  }
  else {
    v3._0_16_ = ZEXT816(8) << 0x40;
    v98 = 0;
    v27 = 8;
    v97 = 0;
    v96 = 0;
    v95 = 0;
    v13 = 0;
    v100 = 0;
    v99 = 0;
    v73 = -1;
  }
  v41 = 0xfffffffffffffec8 as *mut i64;
  v69 *= -0x138;
  loop {
    v68 = v70;
    if v69 == 0 {
      v43 = 2;
      /* kuna: unstructured goto to label_10396ed90 */ panic!("kuna: unstructured goto to label_10396ed90");
    }
    v3._0_16_ = *(&mut v68[-3] as *mut [u8; 16]);
    v29 = SUB165(v3._0_16_,8);
    v107 = SUB167(v3._0_16_,1);
    v14 = SUB161(v3._0_16_,0);
    v109 = ((*((v68 as i64 + -0xb) as *mut u64) as u64) >> 0x18) as [u8; 5];
    v108 = *((v68 as i64 + -0xb) as *mut u64) as [u8; 3];
    __RNvMsF_Csd3o7nXBhynO_6threadNtB5_6Thread8actor_id(&mut v21,a1);
    v34 = __RNvMsF_Csd3o7nXBhynO_6threadNtB5_6Thread16same_draft_owner(a1,&mut v14,&mut v21);
    v69 += 0x138;
    v41 = v42;
    v38 = v64;
    v70 = &mut v68[-0x27];
    v3._0_16_ = v74;
    if !(v34 == 0) {
      break;
    }
  }
  v3._0_16_ = *(&mut v68[-7] as *mut [u8; 16]);
  v41 = v68[-5] as *mut i64;
  v69 = *v41;
  *v41 = v69 + 1;
  if v69 < 0 {
    (*(SoftwareBreakpoint(1,0x10396eef8) as *mut *const ()))();
    return;
  }
  v38 = v68[-4] as *mut i64;
  v43 = *((v68 as i64 + -3) as *mut u8);
  v126 = v68[-0x1f];
  v127 = v68[-0x1e];
  v128 = v68[-0x1d];
  v129 = v68[-0x1c];
  v130 = v68[-0x1b];
  v131 = v68[-0x1a];
  v132 = v68[-0x19];
  v133 = v68[-0x18];
  v118 = v68[-0x27];
  v119 = v68[-0x26];
  v120 = v68[-0x25];
  v121 = v68[-0x24];
  v122 = v68[-0x23];
  v123 = v68[-0x22];
  v124 = v68[-0x21];
  v125 = v68[-0x20];
  v138 = v68[-0x13];
  v139 = v68[-0x12];
  v140 = v68[-0x11];
  v141 = v68[-0x10];
  v134 = v68[-0x17];
  v135 = v68[-0x16];
  v136 = v68[-0x15];
  v137 = v68[-0x14];
  v146 = v68[-0xb];
  v147 = v68[-10];
  v148 = v68[-9];
  v149 = v68[-8];
  v142 = v68[-0xf];
  v143 = v68[-0xe];
  v144 = v68[-0xd];
  v145 = v68[-0xc];
  v76 = v68[-3];
  v116 = ((*((v68 as i64 + -0xb) as *mut u64) as u64) >> 0x20) as u32;
  v113 = ((v76 as u64) >> 0x38) as u8;
  v112 = ((v76 as u64) >> 0x18) as u32;
  v111 = ((v76 as u64) >> 8) as u16;
  v21 = v76 as u8;
  v115._3_1_ = ((*((v68 as i64 + -0xb) as *mut u64) as u64) >> 0x18) as u8;
  v115._0_3_ = ((v68[-2] as u64) >> 0x28) as [u8; 3];
  v114 = v68[-2] as [u8; 5];
// label_10396ed90:
  (*a0).field_0x0 = CONCAT17(v97,CONCAT43(v96,CONCAT21(v95,v13)));
  (*a0).field_0x8 = CONCAT17(v98,v27);
  v11._8_8_ = v149;
  v11._0_8_ = v148;
  (*a0).field_0x100 = v144;
  (*a0).field_0x108 = v145;
  (*a0).field_0x110 = v146;
  (*a0).field_0x118 = v147;
  (*a0).field_0xc0 = v136;
  (*a0).field_0xc8 = v137;
  (*a0).field_0xd0 = v138;
  (*a0).field_0xd8 = v139;
  (*a0).field_0xe0 = v140;
  (*a0).field_0xe8 = v141;
  (*a0).field_0xf0 = v142;
  (*a0).field_0xf8 = v143;
  v9._8_8_ = v127;
  v9._0_8_ = v126;
  v10._8_8_ = v133;
  v10._0_8_ = v132;
  (*a0).field_0x80 = v128;
  (*a0).field_0x88 = v129;
  (*a0).field_0x90 = v130;
  (*a0).field_0x98 = v131;
  *&mut (*a0).field_0xa0 = v10._0_16_;
  (*a0).field_0xb0 = v134;
  (*a0).field_0xb8 = v135;
  v6._8_8_ = v121;
  v6._0_8_ = v120;
  (*a0).field_0x20 = CONCAT71(v89,v15);
  (*a0).field_0x28 = CONCAT35(v92 as [u8; 3],CONCAT41(v91,v90));
  (*a0).field_0x30 = v118;
  (*a0).field_0x38 = v119;
  v7._8_8_ = v123;
  v7._0_8_ = v122;
  v8._8_8_ = v125;
  v8._0_8_ = v124;
  *((*a0).field_0x40 as *mut [u8; 16]) = v6._0_16_;
  *(&mut (*a0).field_0x40[0x10] as *mut [u8; 16]) = v7._0_16_;
  *(&mut (*a0).field_0x40[0x20] as *mut [u8; 16]) = v8._0_16_;
  *(&mut (*a0).field_0x40[0x30] as *mut [u8; 16]) = v9._0_16_;
  (*a0).field_0x168 = 1;
  (*a0).field_0x10 = CONCAT17(v100,v99);
  (*a0).field_0x18 = v73;
  *((*a0).field_0x120 as *mut [u8; 16]) = v11._0_16_;
  *(&mut (*a0).field_0x120[0x10] as *mut [u8; 16]) = v3._0_16_;
  (*a0).field_0x140 = v41;
  (*a0).field_0x148 = v38;
  v4._1_2_ = v111;
  v4[0] = v21;
  v4._3_4_ = v112;
  v4[7] = v113;
  v4._8_5_ = v114;
  v4._13_3_ = v115 as [u8; 3];
  *((*a0).field_0x150 as *mut [u8; 16]) = v4._0_16_;
  *(&mut (*a0).field_0x150[0xd] as *mut u64) = CONCAT44(v116,v115);
  (*a0).field_0x165 = v43;
  if (v87 != 0 && (v69 = v87 * 0x11 + 0x19, v69 != 0)) {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v23 + v87 * -0x10 + -0x10,v69,8);
  }
  if (v85 != 0 && (v69 = v85 * 0x11 + 0x19, v69 != 0)) {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v24 + v85 * -0x10 + -0x10,v69,0x10);
  }
  v69 = *v31;
  *v31 = v69 + -1;
  LORelease();
  if v69 == 1 {
    DataMemoryBarrier(2,1);
    __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtCs5msrwDcjMdD_5watch8snapshot9VersionedINtNtNtNtCs82bWklYMk3w_3std11collections4hash3set7HashSetNtNtCs3D23YHuNlAj_7deltadb5delta9ActorUuidINtNtCs8Mbv00yxnRz_4core4hash18BuildHasherDefaultNtCs8e1SvAfws52_6fxhash8FxHasherEEEE9drop_slowB2n_(&mut v31);
  }
  if v32 != core::ptr::null_mut__ {
    v69 = *v32;
    *v32 = v69 + -1;
    LORelease();
    if v69 == 1 {
      DataMemoryBarrier(2,1);
      __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcNtNtCsd3o7nXBhynO_6thread4user4UserE9drop_slowBK_(&mut v32);
      return;
    }
    return;
  }
  return;
  loop {
    v36 += 1;
    if v61 == v36 {
      break;
    }
// label_10396eb10:
    if *((v38 as i64 + v36 + 0x10) as *mut u8) != b'\n' {
      /* kuna: unstructured goto to label_10396eb2c */ panic!("kuna: unstructured goto to label_10396eb2c");
    }
  }
  v36 = v61;
// label_10396eb2c:
  if v78 - v36 <= 0x80 {
    if v36 <= v78 {
      v61 = v36;
// label_10396eb4c:
      if v78 != v61 {
        /* kuna: unstructured goto to label_10396eb58 */ panic!("kuna: unstructured goto to label_10396eb58");
      }
      if -v36 + 0x20 <= (v78 - v36) + 0x20 {
        v41 = (-v36 + 0x10829c484) as *mut i64;
        v36 = 0x18;
        v61 = v78;
// label_10396ea74:
        v66 = v36 as u8;
        v98 = ((v38 as u64) >> 0x38) as u8;
        v27 = SUB87(v38,0);
        v100 = (v78 >> 0x38) as u8;
        v99 = v78 as [u8; 7];
        v13 = 0x19;
        v26._0_7_ = CONCAT43(v112,CONCAT21(v111,v21));
        v40 = *v38;
        *v38 = v40 + -1;
        LORelease();
        v38 = v41;
        v78 = v61;
        if v40 == 1 {
          DataMemoryBarrier(2,1);
          __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcShE9drop_slowCs4AvsSZ4hCRs_14regex_automata(&mut v27);
        }
        /* kuna: unstructured goto to label_10396eb78 */ panic!("kuna: unstructured goto to label_10396eb78");
      }
      /* kuna: unstructured goto to label_10396eedc */ panic!("kuna: unstructured goto to label_10396eedc");
    }
    __RNvNtNtCs8Mbv00yxnRz_4core5slice5index16slice_index_fail(v36,v78,v78,0x109763be8);
// label_10396eedc:
    __RNvNtCs8Mbv00yxnRz_4core3str16slice_error_fail(0x10829c464,0xa0);
    (*(SoftwareBreakpoint(1,0x10396eef8) as *mut *const ()))();
    return;
  }
// label_10396eb68:
  v66 = 0x19;
// label_10396eb78:
  v106 = ((v26 as u64) >> 0x20) as [u8; 3];
  v77 = v38;
  v105 = v26 as u32;
  if v14 != 0xff && 0x18 < v14 {
    v40 = *(CONCAT35(v108,v29) as *mut i64);
    *(CONCAT35(v108,v29) as *mut i64) = v40 + -1;
    LORelease();
    if v40 == 1 {
      DataMemoryBarrier(2,1);
      __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcShE9drop_slowCs4AvsSZ4hCRs_14regex_automata(&mut v29);
    }
  }
// label_10396eac8:
  v40 = v84;
  if v84 == v28 {
    __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map12HashMapEntryINtNtB7_4sync3ArceEuEE8grow_oneCs5yj3heXl1W2_12delta_common(&mut v28);
  }
  v39 = (v83 + v40 * 0x18) as *mut u8;
  *v39 = v66;
  *(&mut v39[1] as *mut u32) = v105;
  *(&mut v39[4] as *mut u32) = CONCAT31(v106,v105._3_1_);
  *(&mut v39[8] as *mut *mut i64) = v77;
  *(&mut v39[0x10] as *mut u64) = v78;
  v84 = v40 + 1;
  v38 = v77;
// label_10396e724:
  v72 = &mut v72[1];
  if v72 == &mut v5[v35] {
    /* kuna: unstructured goto to label_10396ec20 */ panic!("kuna: unstructured goto to label_10396ec20");
  }
  /* kuna: unstructured goto to label_10396e730 */ panic!("kuna: unstructured goto to label_10396e730");
// label_10396eb58:
  v40 = v61 + 0x10;
  v61 += 1;
  if *((v38 as i64 + v40) as *mut u8) != b' ' {
    /* kuna: unstructured goto to label_10396eb68 */ panic!("kuna: unstructured goto to label_10396eb68");
  }
  /* kuna: unstructured goto to label_10396eb4c */ panic!("kuna: unstructured goto to label_10396eb4c");
}
