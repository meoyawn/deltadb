// Kuna 1.906 unsafe Rust pseudocode, not original or necessarily buildable source.
// Binary SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// Address: 0x102292760
// Symbol: __RINvMs11_NtCs3D23YHuNlAj_7deltadb7historyINtB7_15HistorySnapshotNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorNtB7_12WorktreeFileE16apply_map_insertB10_B1Z_INtNtB9_4text4TextNtNtB9_5delta7DeltaIdB10_EECs9gzNNEMJy83_12delta_runner
// Demangled: <deltadb::history::HistorySnapshot<delta_collections::allocator::ArcAllocator, deltadb::history::WorktreeFile>>::apply_map_insert::<delta_collections::allocator::ArcAllocator, deltadb::history::WorktreeFile, deltadb::text::Text<deltadb::delta::DeltaId, delta_collections::allocator::ArcAllocator>>

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RINvMs11_NtCs3D23YHuNlAj_7deltadb7historyINtB7_15HistorySnapshotNtNtCs2EvyNBZUBuT_17delta_collections9allocator12ArcAllocatorNtB7_12WorktreeFileE16apply_map_insertB10_B1Z_INtNtB9_4text4TextNtNtB9_5delta7DeltaIdB10_EECs9gzNNEMJy83_12delta_runner(mut a0: i64, mut a1: *mut [u8; 16], mut a2: *mut [u8; 16], mut a3: *mut ()) // return-dupe x6
{
  let mut v1: *mut u64; // x13
  let mut v2: *mut u64; // x8
  let mut v3: i64; // x22
  let mut v4: i64; // x24
  let mut v5: u32; // s0 | w12 | w8 | w9
  let mut v6: u8; // w0 | w14 | w15
  let mut v7: u8; // stack - 0x148 | stack - 0x19c | w13 | w16 | w3 | w6
  let mut v8: u32; // w8
  let mut v9: [u8; 5]; // d0 | stack - 0x70 | x28
  let mut v10: [u8; 16]; // q1 | stack - 0x143 | stack - 0x147 | stack - 0x148 | stack - 0x14c | stack - 0x150
  let mut v11: [u8; 16]; // q1 | stack - 0x143 | stack - 0x147 | stack - 0x148 | stack - 0xe0
  let mut v12: [u8; 16]; // q1 | stack - 0x143 | stack - 0x147 | stack - 0x148 | stack - 0xe0
  let mut v13: [u8; 16]; // q0 | stack - 0x133 | stack - 0x137 | stack - 0x13b | stack - 0x13f | stack - 0x140
  let mut v14: [u8; 16]; // d0 | d3 | q0 | q1 | q3 | stack - 0x133 | stack - 0x137 | stack - 0x13b | stack - 0x13f | stack - 0x140 | stack - 0xd0
  let mut v15: [u8; 16]; // q0
  let mut v16: [u8; 16]; // q0 | stack - 0xe0
  let mut v17: *mut u32; // x8
  let mut v18: *mut *const (); // stack - 0x168 | stack - 0x178 | x1 | x11 | x20 | x8
  let mut v19: *mut [u8; 16]; // d0 | stack - 0x100 | stack - 0x170 | x0 | x24 | x9
  let mut v20: *mut *const (); // d0 | q0 | stack - 0x168 | stack - 0xf8
  let mut v21: i32; // stack - 0x150 | w10
  let mut v22: *mut [u8; 16]; // stack - 0x188 | stack - 0x90 | x0 | x19 | x2 | x20 | x27 | x8 | x9
  let mut v23: *mut [u8; 16]; // d0 | stack - 0x170 | x8
  let mut v24: u64; // d0 | d2 | q1 | stack - 0xe0
  let mut v25: [*mut [u8; 16]; 2]; // d0 | stack - 0x70 | x0 | x24 | x28
  let mut v26: u64; // d0 | stack - 0x98 | x20
  let mut v27: i64; // x0 | x12 | x19 | x22 | x23 | x26 | x9
  let mut v28: *mut [u8; 16]; // d0 | stack - 0x198 | stack - 0x70 | x0 | x28 | x9
  let mut v29: *mut i64; // x0 | x10 | x11 | x20 | x24 | x25 | x27 | x8 | x9
  let mut v30: *mut [u8; 16]; // x0 | x10 | x24 | x27
  let mut v31: *mut (); // x0
  let mut v32: *mut i64; // x0 | x10 | x13 | x14 | x15 | x20 | x21 | x22 | x23 | x24 | x25 | x27 | x8 | x9
  let mut v33: u64; // d0 | x1 | x13 | x8
  let mut v34: u64; // x1
  let mut v35: i64; // x11 | x12 | x19 | x21 | x25 | x28 | x8 | x9
  let mut v36: i64; // x8
  let mut v37: *mut i64; // x25 | x8
  let mut v38: *mut u32; // x8
  let mut v39: *mut *const (); // stack - 0x168 | stack - 0x178 | x1 | x11 | x20 | x8
  let mut v40: *mut *const (); // stack - 0x168 | stack - 0x178 | x1 | x11 | x20 | x8
  let mut v41: *mut u64; // stack - 0x180 | x10 | x11 | x19 | x25 | x27 | x8 | x9
  let mut v42: u64; // q0 | x8
  let mut v43: i64; // x25 | x8
  let mut v44: u64; // x8
  let mut v45: *mut *mut [u8; 16]; // x9
  let mut v46: *mut *mut [u8; 16]; // x9
  let mut v47: u32; // w10 | w19 | w22 | w25 | w8 | w9
  let mut v48: u64; // d0 | stack - 0x160 | stack - 0x98 | tmp_ldxn | x10 | x11 | x12 | x20 | x21 | x23 | x26 | x28 | x8 | x9
  let mut v49: u64; // stack - 0x160 | x0 | x10 | x11 | x20 | x21 | x23 | x28 | x8 | x9
  let mut v50: i64; // x12 | x23 | x3
  let mut v51: *mut i64; // x14 | x15 | x17 | x21 | x23 | x24 | x25 | x3 | x8 | x9
  let mut v52: *mut [u8; 16]; // stack - 0x188 | x10 | x19 | x2 | x20 | x24 | x27 | x8
  let mut v53: *mut [u8; 16]; // stack - 0x188 | x19 | x2 | x20 | x27
  let mut v54: *mut u64; // x20
  let mut v55: u32; // s0 | w10 | w19 | w20 | w21 | w24 | w8
  let mut v56: *mut i64; // x0 | x22 | x24 | x9
  let mut v57: *mut i64; // x23
  let mut v58: *mut [u8; 16]; // stack - 0x70 | x0 | x10 | x24
  let mut v59: *mut u64; // stack - 0x180 | x10 | x11 | x19 | x25 | x27 | x8 | x9
  let mut v60: [u8; 16]; // d0 | q0 | stack - 0x150 | x1:x0
  let mut v61: [u8; 16]; // d0 | q0 | q1 | stack - 0x140
  let mut v62: u64; // d0 | stack - 0x130 | stack - 0x140 | stack - 0x190 | x0
  let mut v63: [u8; 16]; // d0 | q0
  let mut v64: u8; // h0
  let mut v65: u8; // s0
  let mut v66: u8; // s0
  let mut v67: u64; // q0 | stack - 0x138
  let mut v68: u64; // d1
  let mut v69: u64; // q1 | stack - 0x148
  let mut v70: u64; // q1
  let mut v71: u64; // q2
  let mut v72: u64; // d3 | stack - 0xd0
  let mut v73: u64; // d3
  let mut v74: u64; // q3 | stack - 0xc8
  let mut v75: u64; // q3
  let mut v76: *mut *const (); // q0 | stack - 0x168 | stack - 0x178 | x1 | x11 | x20 | x8
  let mut v77: u64; // d1 | stack - 0x160 | x21 | x9
  let mut v78: i64; // q1 | stack - 0x158
  let mut v79: u32; // stack - 0x14c | w9
  let mut v80: u8; // stack - 0x148 | stack - 0x19c | w13 | w3 | w6
  let mut v81: u32; // stack - 0x147 | w10 | w8
  let mut v82: u32; // stack - 0x143 | w10 | w9
  let mut v83: u32; // stack - 0x13f | w9
  let mut v84: u32; // stack - 0x13b | w9
  let mut v85: i32; // stack - 0x137 | w2 | w5
  let mut v86: [u8; 3]; // stack - 0x133
  let mut v87: [u8; 16]; // d0 | d1 | q0 | q1 | stack - 0x130 | stack - 0x190 | stack - 0xe0 | x0
  let mut v88: [u8; 16]; // d0 | d1 | q0 | q1 | stack - 0x120 | stack - 0xd0
  let mut v89: i64; // stack - 0x110 | x8 | x9
  let mut v90: *mut *mut [u8; 16]; // d0 | d1 | q0 | stack - 0xf0 | x9
  let mut v91: *mut *const (); // d1 | q0 | q1 | stack - 0xe8
  let mut v92: *mut i64; // q0 | q2 | stack - 0xd8 | x22
  let mut v93: i64; // d0 | d1 | stack - 0x130 | stack - 0xc0
  let mut v94: i64; // q0 | q1 | stack - 0x128 | stack - 0xb8
  let mut v95: i64; // d0 | d1 | d2 | stack - 0x120 | stack - 0xb0
  let mut v96: i64; // q0 | q1 | q2 | stack - 0x118 | stack - 0xa8
  let mut v97: i64; // stack - 0x110 | stack - 0xa0 | x9
  let mut v98: *mut *const (); // stack - 0x88
  let mut v99: *mut *mut [u8; 16]; // stack - 0x80 | x9
  let mut v100: *mut *const (); // stack - 0x78
  
  v56 = (a0 + 0x10) as *mut i64;
  v27 = __RINvMsk_NtCs2EvyNBZUBuT_17delta_collections12cow_hash_mapINtB6_10CowHashMapNtNtCs3D23YHuNlAj_7deltadb7history5MapIdIBU_NtNtCs4z3ic4TTpvl_5bytes5bytes5BytesNtB1d_9MapValuesNtNtB8_9allocator12ArcAllocatorEB2J_E3getB1b_ECs9gzNNEMJy83_12delta_runner(*v56,a2);
  v46 = &mut v19;
  v90 = SUB168(*a2,8);
  v20 = SUB168(*a2,0);
  v24 = SUB168(a2[1],8);
  v91 = SUB168(a2[1],0);
  v92 = v56;
  if v27 != 0 {
    v19 = core::ptr::null_mut__;
    v27 = __RINvMsk_NtCs2EvyNBZUBuT_17delta_collections12cow_hash_mapINtB6_10CowHashMapNtNtCs3D23YHuNlAj_7deltadb7history5MapIdIBU_NtNtCs4z3ic4TTpvl_5bytes5bytes5BytesNtB1d_9MapValuesNtNtB8_9allocator12ArcAllocatorEB2J_E7get_mutB1b_ECs9gzNNEMJy83_12delta_runner(v56,&mut v20);
    if v27 == 0 {
      __RNvNtCs8Mbv00yxnRz_4core6option13unwrap_failed(0x10961be60);
      v56 = core::ptr::null_mut__;
      v46 = v45;
      /* kuna: unstructured goto to label_1022927e0 */ panic!("kuna: unstructured goto to label_1022927e0");
    }
    /* kuna: unstructured goto to label_102292d6c */ panic!("kuna: unstructured goto to label_102292d6c");
  }
// label_1022927e0:
  v19 = 0x1 as *mut [u8; 16];
  v60._0_16_ = *(&mut v46[1] as *mut [u8; 16]);
  v61._0_16_ = *(&mut v46[3] as *mut [u8; 16]);
  v82._0_3_ = SUB163(v60._0_16_,0xd);
  v81 = SUB164(v60._0_16_,9);
  v80 = SUB161(v60._0_16_,8);
  v79 = SUB164(v60._0_16_,4);
  v21 = SUB164(v60._0_16_,0);
  v86 = SUB163(v61._0_16_,0xd);
  v85 = SUB164(v61._0_16_,9);
  v84 = SUB164(v61._0_16_,5);
  v83 = SUB164(v61._0_16_,1);
  v82._3_1_ = SUB161(v61._0_16_,0);
  v87._0_8_ = v46[5] as u64;
  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
  v28 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x1e0,8) as *mut [u8; 16];
  v7 = v80;
  v52 = a2;
  v30 = v58;
  if v28 != core::ptr::null_mut__ {
    v60._8_8_ = 1;
    v60._0_8_ = 1;
    *v28 = v60._0_16_;
    *(v28[1] as *mut u64) = 1;
    *(&mut v28[0x1d][8] as *mut u64) = 0;
    v62 = v87._0_8_;
    if v80 != 2 { // branch-flip
      v48 = &mut v21 as u64 | 8;
      v47 = v79 ^ (((v21 * 0x27220a95) as u32) >> 0x1b | v21 * -0x1bbead60);
      v47 = v80 as u32 ^ (v47 * 0x27220a95 >> 0x1b | v47 * -0x1bbead60);
      v47 = v47 * 0x27220a95 >> 0x1b | v47 * -0x1bbead60;
      if v80 & 1 != 0 { // branch-flip
        v47 = v81 ^ (v47 * 0x27220a95 >> 0x1b | v47 * -0x1bbead60);
        v27 = 0xd;
        v35 = 9;
        v50 = 5;
      }
      else {
        v47 = (v47 * 0x27220a95 >> 0x1b | v47 * -0x1bbead60) ^ 0x14;
        v47 = v47 * 0x27220a95 >> 0x1b | v47 * -0x1bbead60;
        v47 = v81 ^ (v47 * 0x27220a95 >> 0x1b | v47 * -0x1bbead60);
        v47 = v82 ^ (v47 * 0x27220a95 >> 0x1b | v47 * -0x1bbead60);
        v27 = 0x11;
        v35 = 0xd;
        v50 = 9;
      }
      v47 = *((v48 + v50) as *mut u32) ^ (v47 * 0x27220a95 >> 0x1b | v47 * -0x1bbead60);
      v47 = *((v48 + v35) as *mut u32) ^ (v47 * 0x27220a95 >> 0x1b | v47 * -0x1bbead60);
      v47 = *((v48 + v27) as *mut u32) ^ (v47 * 0x27220a95 >> 0x1b | v47 * -0x1bbead60);
    }
    else {
      v47 = v82 ^ ((v81 ^ 0xab13c2e7) * 0x27220a95 >> 0x1b | (v81 ^ 0xab13c2e7) * -0x1bbead60);
      v47 = v83 ^ (v47 * 0x27220a95 >> 0x1b | v47 * -0x1bbead60);
      v47 = v84 ^ (v47 * 0x27220a95 >> 0x1b | v47 * -0x1bbead60);
    }
    v47 *= 0x27220a95;
    v56 = (v47 as u64) as *mut i64;
    v29 = __RNvXs2_NtCs2EvyNBZUBuT_17delta_collections9allocatorINtB5_7ArcNodeINtNtB7_12cow_hash_map14CowHashMapNodeNtNtCs3D23YHuNlAj_7deltadb7history5MapIdINtB15_10CowHashMapNtNtCs4z3ic4TTpvl_5bytes5bytes5BytesNtB1G_9MapValuesNtB5_12ArcAllocatorEB3r_EEINtB5_4NodeB12_E8make_mutCs9gzNNEMJy83_12delta_runner(v87._0_8_) as *mut i64;
    v52 = core::ptr::null_mut__;
    v27 = 0;
    while  {
      v35 = *v29;
      v35 == 0
    } {
      v8 = 1 << ((v47 >> ((v52 as u32 & 0x1f) as u64) & 0x1f) as u64);
      v5 = *(&mut v29[0x22] as *mut u32);
      v55 = v5 & v8 - 1;
      v64 = POPCOUNT((v55 >> 8) as u8);
      v65 = POPCOUNT((v55 >> 0x10) as u8);
      v66 = POPCOUNT((v55 >> 0x18) as u8);
      v9 = CONCAT41(CONCAT13(v66,CONCAT12(v65,CONCAT11(v64,POPCOUNT(v55 as u8)))) >> 8,POPCOUNT(v55 as u8) + v64 + v65 + v66);
      v48 = v9 as u64;
      v57 = &mut v29[v48];
      if v5 & v8 == 0 {
        *(&mut v29[0x22] as *mut u32) = v5 | v8;
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
        v30 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x128,8) as *mut [u8; 16];
        if v30 == core::ptr::null_mut__ {
          /* kuna: unstructured goto to label_1022937b8 */ panic!("kuna: unstructured goto to label_1022937b8");
        }
        v61._8_8_ = 1;
        v61._0_8_ = 1;
        *v30 = v61._0_16_;
        *(v30[1] as *mut u64) = 1;
        *((v30[0xd] as i64 + 8) as *mut u64) = 0;
        v55 = *(&mut v29[1] as *mut u32);
        v58 = (v55 as u64) as *mut [u8; 16];
        v26 = v48;
        if v55 < (v9 as u32) {
          /* kuna: unstructured goto to label_1022937c4 */ panic!("kuna: unstructured goto to label_1022937c4");
        }
        if v55 == 0x20 {
          v22 = v30;
          __RNvNtCs8Mbv00yxnRz_4core6result13unwrap_failed(_called__Result::unwrap____on_an__Err__valueassertion_failed__self_is_char_boundary_new_len_Expected_tool_id_and_argumentsNarrow_the_query_or_filter_by_server_if_matches_were_omitted_Tool_metadata_serializes_,0x2b,&mut v22,0x10961bd58,0x10961bdd0);
          v35 = v36;
          break;
        }
        memmove(&mut v57[3],&mut v57[2],(v58 as i64 - v48) * 8);
        v57[2] = v30 as i64;
        *(&mut v29[1] as *mut u32) = v55 + 1;
      }
      v29 = __RNvXs2_NtCs2EvyNBZUBuT_17delta_collections9allocatorINtB5_7ArcNodeINtNtB7_12cow_hash_map14CowHashMapNodeNtNtCs3D23YHuNlAj_7deltadb7history5MapIdINtB15_10CowHashMapNtNtCs4z3ic4TTpvl_5bytes5bytes5BytesNtB1G_9MapValuesNtB5_12ArcAllocatorEB3r_EEINtB5_4NodeB12_E8make_mutCs9gzNNEMJy83_12delta_runner(&mut v57[2]) as *mut i64;
      v27 += 1;
      v52 = ((v52 as u32 + 5) as u64) as *mut [u8; 16];
    }
    if v35 != 1 { // branch-flip
      v32 = v29[2] as *mut i64;
      v27 = v29[3];
      if v27 != 0 {
        v35 = v27 * 0x30;
        if v7 & 1 != 0 { // branch-flip
          v51 = v32;
          loop {
            v6 = *(&mut v51[1] as *mut u8);
            if ((v7 == 2) == (v6 == 2) && (((v6 == 2 || (v6 == v7 & 1 && *v51 == CONCAT44(v79,v21))) && (*((v51 as i64 + 0x11) as *mut i64) == CONCAT44(v84,v83) && *((v51 as i64 + 9) as *mut i64) == CONCAT44(v82,v81))))) {
              /* kuna: unstructured goto to label_102292cd0 */ panic!("kuna: unstructured goto to label_102292cd0");
            }
            v51 = &mut v51[6];
            v35 -= 0x30;
            if !(v35 != 0) {
              break;
            }
          }
        }
        else {
          v51 = (v32 as i64 + 9) as *mut i64;
          loop {
            v6 = *((v51 as i64 + -1) as *mut u8);
            if (v7 == 2) == (v6 == 2) {
              if v6 != 2 { // branch-flip
                if (v6 == v7 & 1 && *((v51 as i64 + -9) as *mut i64) == CONCAT44(v79,v21) && ((*v51 == CONCAT44(v82,v81) && v51[1] == CONCAT44(v84,v83)) && *(&mut v51[2] as *mut i32) == v85)) {
// label_102292ccc:
                  v51 = (v51 as i64 + -9) as *mut i64;
                  /* kuna: unstructured goto to label_102292cd0 */ panic!("kuna: unstructured goto to label_102292cd0");
                }
              }
              else if v51[1] == CONCAT44(v84,v83) && *v51 == CONCAT44(v82,v81) {
                /* kuna: unstructured goto to label_102292ccc */ panic!("kuna: unstructured goto to label_102292ccc");
              }
            }
            v51 = &mut v51[6];
            v35 -= 0x30;
            if !(v35 != 0) {
              break;
            }
          }
        }
      }
      if v27 == v29[1] {
        __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map12HashMapEntryNtNtCs3D23YHuNlAj_7deltadb5delta7DeltaIdNtNtBR_5btree11BTreeNodeIdEE8grow_oneB1U_(&mut v29[1]);
        v32 = v29[2] as *mut i64;
      }
      v59 = &mut v32[v27 * 6] as *mut u64;
      *v59 = v20 as u64;
      v59[1] = v90 as u64;
      v16._8_8_ = v24;
      v16._0_8_ = v91 as u64;
      *(&mut v59[2] as *mut [u8; 16]) = v16._0_16_;
      v59[4] = v28 as u64;
      *(&mut v59[5] as *mut u32) = v47;
      v29[3] = v27 + 1;
    }
    else {
      v37 = &mut v29[1];
      v48 = v29[0x19];
      v59 = &mut v29[2] as *mut u64;
      v32 = v37;
      if 5 <= v48 {
        v32 = *v37 as *mut i64;
      }
      v35 = 200;
      v41 = &mut v29[0x19] as *mut u64;
      if 5 <= v48 {
        v35 = 0x10;
        v41 = v59;
      }
      if *((v29 as i64 + v35) as *mut i64) != 0 {
        v35 = *((v29 as i64 + v35) as *mut i64) * 0x30;
        if v7 & 1 != 0 { // branch-flip
          v51 = v32;
          loop {
            v6 = *(&mut v51[1] as *mut u8);
            if ((v7 == 2) == (v6 == 2) && (((v6 == 2 || (v6 == v7 & 1 && *v51 == CONCAT44(v79,v21))) && (*((v51 as i64 + 0x11) as *mut i64) == CONCAT44(v84,v83) && *((v51 as i64 + 9) as *mut i64) == CONCAT44(v82,v81))))) {
              /* kuna: unstructured goto to label_102292cd0 */ panic!("kuna: unstructured goto to label_102292cd0");
            }
            v51 = &mut v51[6];
            v35 -= 0x30;
            if !(v35 != 0) {
              break;
            }
          }
        }
        else {
          v51 = (v32 as i64 + 9) as *mut i64;
          loop {
            v6 = *((v51 as i64 + -1) as *mut u8);
            if (v7 == 2) == (v6 == 2) {
              if v6 != 2 { // branch-flip
                if (v6 == v7 & 1 && *((v51 as i64 + -9) as *mut i64) == CONCAT44(v79,v21) && ((*v51 == CONCAT44(v82,v81) && v51[1] == CONCAT44(v84,v83)) && *(&mut v51[2] as *mut i32) == v85)) {
// label_102292bdc:
                  v51 = (v51 as i64 + -9) as *mut i64;
                  /* kuna: unstructured goto to label_102292cd0 */ panic!("kuna: unstructured goto to label_102292cd0");
                }
              }
              else if v51[1] == CONCAT44(v84,v83) && *v51 == CONCAT44(v82,v81) {
                /* kuna: unstructured goto to label_102292bdc */ panic!("kuna: unstructured goto to label_102292bdc");
              }
            }
            v51 = &mut v51[6];
            v35 -= 0x30;
            if !(v35 != 0) {
              break;
            }
          }
        }
      }
      if (5 <= v48 && (0x20 <= *v59)) {
        __RNvMsk_NtCs2EvyNBZUBuT_17delta_collections12cow_hash_mapINtB5_10CowHashMapNtNtCs3D23YHuNlAj_7deltadb7history5MapIdIBT_NtNtCs4z3ic4TTpvl_5bytes5bytes5BytesNtB1c_9MapValuesNtNtB7_9allocator12ArcAllocatorEB2I_E15split_leaf_nodeB1e_(v29,&mut v20,v28,v56,v27);
      }
      else {
        if 5 <= v48 { // branch-flip
          v49 = v48;
          v48 = *v59;
        }
        else {
          v49 = 4;
        }
        if v48 != v49 { // branch-flip
          v59 = v41;
        }
        else {
          __RNvMsd_CsbBzRLphz2l6_8smallvecINtB5_8SmallVecAINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map12HashMapEntryNtNtCs3D23YHuNlAj_7deltadb7history5MapIdINtBL_10CowHashMapNtNtCs4z3ic4TTpvl_5bytes5bytes5BytesNtB1O_9MapValuesNtNtBN_9allocator12ArcAllocatorEEj4_E21reserve_one_uncheckedCs9gzNNEMJy83_12delta_runner(v37);
          v32 = *v37 as i64;
          v48 = *v59;
        }
        v52 = (v32 as i64 + v48 * 0x30) as *mut [u8; 16];
        v15._8_8_ = v90 as u64;
        v15._0_8_ = v20 as u64;
        *v52 = v15._0_16_;
        *(v52[1] as *mut *mut *const ()) = v91;
        *(&mut v52[1][8] as *mut u64) = v24;
        *(v52[2] as *mut *mut [u8; 16]) = v28;
        *(&mut v52[2][8] as *mut u32) = v47;
        *v59 = *v59 + 1;
      }
    }
    /* kuna: unstructured goto to label_102292d5c */ panic!("kuna: unstructured goto to label_102292d5c");
  }
// label_102293778:
  v58 = v30;
  a2 = v53;
  __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x1e0);
// label_102293784:
  v19 = v25 as *mut [u8; 16];
  v20 = __RNvXsd_NtNtNtCs8Mbv00yxnRz_4core3fmt3num3impyNtB9_7Display3fmt;
  v90 = &mut v22;
  v91 = __RNvXsd_NtNtNtCs8Mbv00yxnRz_4core3fmt3num3impyNtB9_7Display3fmt;
  v22 = a2;
  __RNvNtCs8Mbv00yxnRz_4core9panicking9panic_fmt(0x109391d51,&mut v19,0x109621950);
// label_1022937b8:
  __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x128);
// label_1022937c4:
  a2 = v52;
  v22 = &mut v26 as *mut [u8; 16];
  v98 = __RNvXsd_NtNtNtCs8Mbv00yxnRz_4core3fmt3num3impyNtB9_7Display3fmt;
  v99 = v25;
  v100 = __RNvXsd_NtNtNtCs8Mbv00yxnRz_4core3fmt3num3impyNtB9_7Display3fmt;
  v25[0] = v58;
  __RNvNtCs8Mbv00yxnRz_4core9panicking9panic_fmt(0x109391d51,&mut v22,0x109621950);
  /* kuna: unstructured goto to label_1022937f8 */ panic!("kuna: unstructured goto to label_1022937f8");
// label_102292f00:
  v56 = &mut v29[4];
  if a3 != core::ptr::null_mut__ { // branch-flip
    v32 = __RINvMsk_NtCs2EvyNBZUBuT_17delta_collections12cow_hash_mapINtB6_10CowHashMapNtNtCs3D23YHuNlAj_7deltadb7history5MapIdIBU_NtNtCs4z3ic4TTpvl_5bytes5bytes5BytesNtB1d_9MapValuesNtNtB8_9allocator12ArcAllocatorEB2J_E3getB1b_ECs9gzNNEMJy83_12delta_runner(*((a3 as i64 + 0x10) as *mut u64),a2) as *mut i64;
    if v32 != core::ptr::null_mut__ {
      v47 = ((v48 >> 0x20) as u32 ^ (((v48 as i32 * 0x27220a95) as u32) >> 0x1b | v48 as i32 * -0x1bbead60)) * 0x27220a95;
      v49 = v48;
      if 4 <= v48 { // branch-flip
        v30 = v58;
        loop {
          v52 = (*v30 as i64 + 4) as *mut [u8; 16];
          v47 = (*(*v30 as *mut u32) ^ (v47 >> 0x1b | v47 << 5)) * 0x27220a95;
          v49 -= 4;
          v30 = v52;
          if !(3 < v49) {
            break;
          }
        }
      }
      else {
        v52 = v58;
      }
      v27 = *v32;
      if v49 != 0 {
        v55 = ((*v52)[0] as u8) as u32 ^ (v47 >> 0x1b | v47 << 5);
        v47 = v55 * 0x27220a95;
        if v49 != 1 {
          v55 = *((*v52 as i64 + 1) as *mut u8) as u32 ^ (v47 >> 0x1b | v55 * -0x1bbead60);
          v47 = v55 * 0x27220a95;
          if v49 != 2 {
            v47 = (*((*v52 as i64 + 2) as *mut u8) as u32 ^ (v47 >> 0x1b | v55 * -0x1bbead60)) * 0x27220a95;
          }
        }
      }
      v55 = 0;
      v35 = *((v27 + 0x10) as *mut i64);
      while v35 == 0 {
        v5 = 1 << ((v47 >> ((v55 & 0x1f) as u64) & 0x1f) as u64);
        if *((v27 + 0x120) as *mut u32) & v5 == 0 {
          /* kuna: unstructured goto to label_1022933e8 */ panic!("kuna: unstructured goto to label_1022933e8");
        }
        v5 = *((v27 + 0x120) as *mut u32) & v5 - 1;
        v64 = POPCOUNT((v5 >> 8) as u8);
        v65 = POPCOUNT((v5 >> 0x10) as u8);
        v66 = POPCOUNT((v5 >> 0x18) as u8);
        v27 = *((v27 + CONCAT41(CONCAT13(v66,CONCAT12(v65,CONCAT11(v64,POPCOUNT(v5 as u8)))) >> 8,POPCOUNT(v5 as u8) + v64 + v65 + v66) as u64 * 8 + 0x20) as *mut i64);
        v55 += 5;
        v35 = *((v27 + 0x10) as *mut i64);
      }
      if v35 != 1 { // branch-flip
        if *((v27 + 0x28) as *mut i64) != 0 {
          v35 = *((v27 + 0x20) as *mut i64);
          v27 = *((v27 + 0x28) as *mut i64) * 0x70;
          loop {
            if (*((v35 + 0x10) as *mut u64) == v48 && (v31 = *((v35 + 8) as *mut *mut ()), memcmp(v31,v58,v48) == 0)) {
              /* kuna: unstructured goto to label_1022935bc */ panic!("kuna: unstructured goto to label_1022935bc");
            }
            v35 += 0x70;
            v27 -= 0x70;
            if !(v27 != 0) {
              break;
            }
          }
        }
      }
      else {
        v49 = *((v27 + 0x1d8) as *mut u64);
        if 5 <= v49 { // branch-flip
          v35 = *((v27 + 0x18) as *mut i64);
          v49 = *((v27 + 0x20) as *mut u64);
        }
        else {
          v35 = v27 + 0x18;
        }
        if v49 != 0 {
          v27 = v49 * 0x70;
          loop {
            if (*((v35 + 0x10) as *mut u64) == v48 && (v31 = *((v35 + 8) as *mut *mut ()), memcmp(v31,v58,v48) == 0)) {
              /* kuna: unstructured goto to label_1022935bc */ panic!("kuna: unstructured goto to label_1022935bc");
            }
            v35 += 0x70;
            v27 -= 0x70;
            if !(v27 != 0) {
              break;
            }
          }
        }
      }
    }
  }
  else {
    v48 = v29[0xc];
    v32 = v29[4] as *mut i64;
    if v48 <= 1 {
      v32 = v56;
    }
    v27 = 0x28;
    v59 = &mut v29[5] as *mut u64;
    if v48 <= 1 {
      v27 = 0x60;
      v59 = &mut v29[0xc] as *mut u64;
    }
    v27 = *((v29 as i64 + v27) as *mut i64);
    if v27 != 0 {
      v48 = v27 - 1;
      v32 = &mut v32[v27 * 8 + -2];
      loop {
        *v59 = v48;
        v51 = &mut v32[-8];
        (**((v32[-2] + 0x20) as *mut *mut *const ()))(v32[1],v32[-1],*v32);
        v48 -= 1;
        v32 = v51;
        if !(v48 != 0xffffffffffffffff) {
          break;
        }
      }
    }
  }
  /* kuna: unstructured goto to label_1022933e8 */ panic!("kuna: unstructured goto to label_1022933e8");
// label_1022935e4:
  v27 += 1;
// label_1022935e8:
  v49 += 1;
  if v49 == v48 {
    /* kuna: unstructured goto to label_102293728 */ panic!("kuna: unstructured goto to label_102293728");
  }
  /* kuna: unstructured goto to label_1022935f4 */ panic!("kuna: unstructured goto to label_1022935f4");
// label_102293728:
  v49 = *v41;
  /* kuna: unstructured goto to label_10229372c */ panic!("kuna: unstructured goto to label_10229372c");
// label_1022935bc:
  v41 = &mut v29[0xc] as *mut u64;
  v49 = *v41;
  v59 = &mut v29[5] as *mut u64;
  v27 = 0;
  v48 = *v59;
  if v49 <= 1 {
    v48 = v49;
  }
  if v48 != 0 {
    v49 = 0;
// label_1022935f4:
    v42 = *v41;
    v33 = *v59;
    if v42 <= 1 {
      v33 = v42;
    }
    if v33 <= v49 {
      /* kuna: unstructured goto to label_1022938ac */ panic!("kuna: unstructured goto to label_1022938ac");
    }
    v32 = *v56 as *mut i64;
    if v42 <= 1 {
      v32 = v56;
    }
    v42 = *((v35 + 0x60) as *mut u64);
    v50 = v35 + 0x20;
    if 2 <= v42 {
      v50 = *((v35 + 0x20) as *mut i64);
      v42 = *((v35 + 0x28) as *mut u64);
    }
    v1 = &mut v32[v49 * 8] as *mut u64;
    if v42 != 0 {
      v43 = v42 << 6;
      v7 = *(&mut v1[1] as *mut u8);
      if v7 & 1 != 0 { // branch-flip
        v51 = (v50 + 9) as *mut i64;
        loop {
          if ((*((v51 as i64 + -9) as *mut u64) == *v1 && (*((v51 as i64 + -1) as *mut u8) == v7)) && (v51[1] == *((v1 as i64 + 0x11) as *mut i64) && *v51 == *((v1 as i64 + 9) as *mut i64))) {
            /* kuna: unstructured goto to label_1022935e4 */ panic!("kuna: unstructured goto to label_1022935e4");
          }
          v51 = &mut v51[8];
          v43 -= 0x40;
          if !(v43 != 0) {
            break;
          }
        }
      }
      else {
        v51 = (v50 + 9) as *mut i64;
        loop {
          if ((*((v51 as i64 + -9) as *mut u64) == *v1 && (*((v51 as i64 + -1) as *mut u8) == v7)) && ((*v51 == *((v1 as i64 + 9) as *mut i64) && v51[1] == *((v1 as i64 + 0x11) as *mut i64)) && *(&mut v51[2] as *mut i32) == *((v1 as i64 + 0x19) as *mut i32))) {
            /* kuna: unstructured goto to label_1022935e4 */ panic!("kuna: unstructured goto to label_1022935e4");
          }
          v51 = &mut v51[8];
          v43 -= 0x40;
          if !(v43 != 0) {
            break;
          }
        }
      }
    }
    if v27 != 0 {
      v42 = v49 - v27;
      if v33 > v42 {
        v2 = &mut v32[v42 * 8] as *mut u64;
        v19 = *v2 as *mut [u8; 16];
        v20 = v2[1] as *mut *const ();
        v90 = v2[2] as *mut *mut [u8; 16];
        v91 = v2[3] as *mut *const ();
        v24 = v2[4];
        v92 = v2[5] as *mut i64;
        v72 = *(*(&mut v2[6] as *mut [u8; 16]) as *mut u64);
        v74 = v2[7];
        v14._0_16_ = *(&mut v2[6] as *mut [u8; 16]);
        v33 = *v1;
        v42 = v1[1];
        v68 = v1[2];
        v70 = v1[3];
        v71 = v1[5];
        v73 = v1[6];
        v75 = v1[7];
        v2[4] = v1[4];
        v2[5] = v71;
        v2[6] = v73;
        v2[7] = v75;
        *v2 = v33;
        v2[1] = v42;
        v2[2] = v68;
        v2[3] = v70;
        v1[4] = v24;
        v1[5] = v92 as u64;
        v1[6] = v72;
        v1[7] = v74;
        *v1 = v19 as u64;
        v1[1] = v20 as u64;
        v1[2] = v90 as u64;
        v1[3] = v91 as u64;
        /* kuna: unstructured goto to label_1022935e8 */ panic!("kuna: unstructured goto to label_1022935e8");
      }
      __RNvNtCs8Mbv00yxnRz_4core9panicking18panic_bounds_check(v42,v33,0x1096182b8); // return-dupe, warn: funcboundflow: fall-through reached the next function entry; truncating flow here
    }
    /* kuna: unstructured goto to label_1022935e8 */ panic!("kuna: unstructured goto to label_1022935e8");
  }
// label_10229372c:
  v32 = *v56 as *mut i64;
  if v49 <= 1 {
    v59 = v41;
    v32 = v56;
  }
  v49 = *v59;
  if v48 - v27 < v49 {
    v32 = &mut v32[v49 * 8 + -2];
    loop {
      v49 -= 1;
      *v59 = v49;
      v51 = &mut v32[-8];
      (**((v32[-2] + 0x20) as *mut *mut *const ()))(v32[1],v32[-1],*v32);
      v32 = v51;
      if !(v48 - v27 < v49) {
        break;
      }
    }
  }
// label_1022933e8:
  (*(**(a2[4] as *mut *mut u64) as *mut *const ()))(&mut v24,(a2[5] as i64 + 8) as *mut u64,*((a2[4] as i64 + 8) as *mut u64),*(a2[5] as *mut u64));
  v20 = SUB168(*a1,8);
  v19 = SUB168(*a1,0);
  v91 = SUB168(a1[1],8);
  v90 = SUB168(a1[1],0);
  v48 = v29[0xc];
  v59 = &mut v29[5] as *mut u64;
  v32 = v29[4] as *mut i64;
  if v48 <= 1 {
    v32 = v56;
  }
  v27 = 0x28;
  v41 = v59;
  if v48 <= 1 {
    v27 = 0x60;
    v48 = 1;
    v41 = &mut v29[0xc] as *mut u64;
  }
  v49 = *((v29 as i64 + v27) as *mut u64);
  if v49 == v48 {
    __RNvMsd_CsbBzRLphz2l6_8smallvecINtB5_8SmallVecANtNtCs3D23YHuNlAj_7deltadb7history8MapValuej1_E21reserve_one_uncheckedCs9gzNNEMJy83_12delta_runner(v56);
    v32 = *v56 as *mut i64;
    v49 = *v59;
    v41 = v59;
  }
  v32 = &mut v32[v49 * 8];
  v32[4] = v24;
  v32[5] = v92 as i64;
  v32[6] = v14._0_8_;
  v32[7] = v14._8_8_;
  *v32 = v19 as i64;
  v32[1] = v20 as i64;
  v32[2] = v90 as i64;
  v32[3] = v91 as i64;
  *v41 = *v41 + 1;
  return;
// label_102292cd0:
  v22 = v51[4] as *mut [u8; 16];
  v51[4] = v28 as i64;
  v48 = *(*v22 as *mut u64);
  *(*v22 as *mut u64) = v48 - 1;
  LORelease();
  if v48 == 1 {
    DataMemoryBarrier(2,1);
    __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map14CowHashMapNodeNtNtCs4z3ic4TTpvl_5bytes5bytes5BytesNtNtCs3D23YHuNlAj_7deltadb7history9MapValuesNtNtBL_9allocator12ArcAllocatorEE9drop_slowB2q_(&mut v22);
  }
// label_102292d5c:
  v27 = __RINvMsk_NtCs2EvyNBZUBuT_17delta_collections12cow_hash_mapINtB6_10CowHashMapNtNtCs3D23YHuNlAj_7deltadb7history5MapIdIBU_NtNtCs4z3ic4TTpvl_5bytes5bytes5BytesNtB1d_9MapValuesNtNtB8_9allocator12ArcAllocatorEB2J_E7get_mutB1b_ECs9gzNNEMJy83_12delta_runner(v62,&mut v21);
  if v27 != 0 {
// label_102292d6c:
    v48 = *(a2[3] as *mut u64);
    v47 = (v48 >> 0x20) as u32 ^ (((v48 as i32 * 0x27220a95) as u32) >> 0x1b | v48 as i32 * -0x1bbead60);
    v17 = *((a2[2] as i64 + 8) as *mut *mut u32);
    while  {
      v55 = v47 * 0x27220a95;
      4 <= v48
    } {
      v38 = &mut v17[1];
      v47 = *v17 ^ (v55 >> 0x1b | v47 * -0x1bbead60);
      v48 -= 4;
      v17 = v38;
    }
    if v48 != 0 {
      v47 = *(v17 as *mut u8) as u32 ^ (v55 >> 0x1b | v47 * -0x1bbead60);
      v55 = v47 * 0x27220a95;
      if v48 != 1 {
        v47 = *((v17 as i64 + 1) as *mut u8) as u32 ^ (v55 >> 0x1b | v47 * -0x1bbead60);
        v55 = v47 * 0x27220a95;
        if v48 != 2 {
          v55 = (*((v17 as i64 + 2) as *mut u8) as u32 ^ (v55 >> 0x1b | v47 * -0x1bbead60)) * 0x27220a95;
        }
      }
    }
    v56 = __RNvXs2_NtCs2EvyNBZUBuT_17delta_collections9allocatorINtB5_7ArcNodeINtNtB7_12cow_hash_map14CowHashMapNodeNtNtCs4z3ic4TTpvl_5bytes5bytes5BytesNtNtCs3D23YHuNlAj_7deltadb7history9MapValuesNtB5_12ArcAllocatorEEINtB5_4NodeB12_E8make_mutCs9gzNNEMJy83_12delta_runner(v27) as *mut i64;
    v47 = 0;
    v35 = *v56;
    while v35 == 0 {
      v5 = 1 << ((v55 >> ((v47 & 0x1f) as u64) & 0x1f) as u64);
      if *(&mut v56[0x22] as *mut u32) & v5 == 0 {
        v48 = *(a2[3] as *mut u64);
        /* kuna: unstructured goto to label_102292f60 */ panic!("kuna: unstructured goto to label_102292f60");
      }
      v5 = *(&mut v56[0x22] as *mut u32) & v5 - 1;
      v64 = POPCOUNT((v5 >> 8) as u8);
      v65 = POPCOUNT((v5 >> 0x10) as u8);
      v66 = POPCOUNT((v5 >> 0x18) as u8);
      v56 = __RNvXs2_NtCs2EvyNBZUBuT_17delta_collections9allocatorINtB5_7ArcNodeINtNtB7_12cow_hash_map14CowHashMapNodeNtNtCs4z3ic4TTpvl_5bytes5bytes5BytesNtNtCs3D23YHuNlAj_7deltadb7history9MapValuesNtB5_12ArcAllocatorEEINtB5_4NodeB12_E8make_mutCs9gzNNEMJy83_12delta_runner(&mut v56[CONCAT41(CONCAT13(v66,CONCAT12(v65,CONCAT11(v64,POPCOUNT(v5 as u8)))) >> 8,POPCOUNT(v5 as u8) + v64 + v65 + v66) as u64 + 2]) as *mut i64;
      v47 += 5;
      v35 = *v56;
    }
    if v35 != 1 { // branch-flip
      v48 = *(a2[3] as *mut u64);
      if v56[3] != 0 {
        v29 = v56[2] as *mut i64;
        v35 = v56[3] * 0x70;
        loop {
          if v29[2] == v48 {
            v58 = *((a2[2] as i64 + 8) as *mut *mut [u8; 16]);
            v31 = v29[1] as *mut ();
            if memcmp(v31,v58,v48) == 0 {
              /* kuna: unstructured goto to label_102292f00 */ panic!("kuna: unstructured goto to label_102292f00");
            }
          }
          v29 = &mut v29[0xe];
          v35 -= 0x70;
          if !(v35 != 0) {
            break;
          }
        }
      }
    }
    else {
      v29 = v56[1] as *mut i64;
      if (v56[0x39] as u64) <= 4 {
        v29 = &mut v56[1];
      }
      v35 = 0x10;
      if (v56[0x39] as u64) <= 4 {
        v35 = 0x1c8;
      }
      v48 = *(a2[3] as *mut u64);
      if *((v56 as i64 + v35) as *mut i64) != 0 {
        v35 = *((v56 as i64 + v35) as *mut i64) * 0x70;
        loop {
          if v29[2] == v48 {
            v58 = *((a2[2] as i64 + 8) as *mut *mut [u8; 16]);
            v31 = v29[1] as *mut ();
            if memcmp(v31,v58,v48) == 0 {
              /* kuna: unstructured goto to label_102292f00 */ panic!("kuna: unstructured goto to label_102292f00");
            }
          }
          v29 = &mut v29[0xe];
          v35 -= 0x70;
          if !(v35 != 0) {
            break;
          }
        }
      }
    }
// label_102292f60:
    (*(**(a2[2] as *mut *mut u64) as *mut *const ()))(&mut v23,(a2[3] as i64 + 8) as *mut u64,*((a2[2] as i64 + 8) as *mut u64),v48);
    (*(**(a2[4] as *mut *mut u64) as *mut *const ()))(&mut v24,(a2[5] as i64 + 8) as *mut u64,*((a2[4] as i64 + 8) as *mut u64),*(a2[5] as *mut u64));
    v49 = v77;
    v18 = v76;
    v69 = *((*a1 as i64 + 8) as *mut u64);
    v62 = *(a1[1] as *mut u64);
    v67 = *(&mut a1[1][8] as *mut u64);
    v79 = ((*(*a1 as *mut u64) as u64) >> 0x20) as u32;
    v21 = *(*a1 as *mut u64) as i32;
    v82._0_3_ = ((v69 as u64) >> 0x28) as [u8; 3];
    v81 = ((v69 as u64) >> 8) as u32;
    v80 = v69 as u8;
    v84._0_3_ = ((v62 as u64) >> 0x28) as [u8; 3];
    v83 = ((v62 as u64) >> 8) as u32;
    v82._3_1_ = v62 as u8;
    v86 = ((v67 as u64) >> 0x28) as [u8; 3];
    v85 = ((v67 as u64) >> 8) as i32;
    v84._3_1_ = v67 as u8;
    v87._8_8_ = v92 as u64;
    v87._0_8_ = v24;
    v88._0_16_ = v14._0_16_;
    v89 = 1;
    v47 = ((v77 >> 0x20) as u32 ^ (((v77 as i32 * 0x27220a95) as u32) >> 0x1b | v77 as i32 * -0x1bbead60)) * 0x27220a95;
    v52 = (v47 as u64) as *mut [u8; 16];
    v40 = v76;
    v48 = v77;
    if 4 <= v77 {
      v39 = v76;
      loop {
        v40 = &mut v39[4];
        v47 = (*(v39 as *mut u32) ^ ((v52 as u32) >> 0x1b | (v52 as u32) << 5)) * 0x27220a95;
        v52 = (v47 as u64) as *mut [u8; 16];
        v48 -= 4;
        v39 = v40;
        if !(3 < v48) {
          break;
        }
      }
    }
    if v48 != 0 {
      v47 = (*v40 as u8) as u32 ^ (v47 >> 0x1b | v47 << 5);
      v55 = v47 * 0x27220a95;
      v52 = (v55 as u64) as *mut [u8; 16];
      if v48 != 1 {
        v47 = (v40[1] as u8) as u32 ^ (v55 >> 0x1b | v47 * -0x1bbead60);
        v55 = v47 * 0x27220a95;
        v52 = (v55 as u64) as *mut [u8; 16];
        if v48 != 2 {
          v52 = ((((v40[2] as u8) as u32 ^ (v55 >> 0x1b | v47 * -0x1bbead60)) * 0x27220a95) as u64) as *mut [u8; 16];
        }
      }
    }
    v56 = __RNvXs2_NtCs2EvyNBZUBuT_17delta_collections9allocatorINtB5_7ArcNodeINtNtB7_12cow_hash_map14CowHashMapNodeNtNtCs4z3ic4TTpvl_5bytes5bytes5BytesNtNtCs3D23YHuNlAj_7deltadb7history9MapValuesNtB5_12ArcAllocatorEEINtB5_4NodeB12_E8make_mutCs9gzNNEMJy83_12delta_runner(v27) as *mut i64;
    v47 = 0;
    v57 = core::ptr::null_mut__;
    v30 = v58;
    loop {
      v55 = v52 as u32;
      if *v56 != 0 {
        break;
      }
      v8 = 1 << ((v55 >> ((v47 & 0x1f) as u64) & 0x1f) as u64);
      v5 = *(&mut v56[0x22] as *mut u32);
      v55 = v5 & v8 - 1;
      v64 = POPCOUNT((v55 >> 8) as u8);
      v65 = POPCOUNT((v55 >> 0x10) as u8);
      v66 = POPCOUNT((v55 >> 0x18) as u8);
      v9 = CONCAT41(CONCAT13(v66,CONCAT12(v65,CONCAT11(v64,POPCOUNT(v55 as u8)))) >> 8,POPCOUNT(v55 as u8) + v64 + v65 + v66);
      v28 = (v9 as u64) as *mut [u8; 16];
      v58 = v30;
      if v5 & v8 == 0 {
        *(&mut v56[0x22] as *mut u32) = v5 | v8;
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
        v58 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x1e0,8) as *mut [u8; 16];
        v53 = a2;
        if v58 == core::ptr::null_mut__ {
          /* kuna: unstructured goto to label_102293778 */ panic!("kuna: unstructured goto to label_102293778");
        }
        v63._8_8_ = 1;
        v63._0_8_ = 1;
        *v58 = v63._0_16_;
        *(v58[1] as *mut *mut [u8; 16]) = 0x1 as *mut [u8; 16];
        *((v58[0x1d] as i64 + 8) as *mut *mut [u8; 16]) = core::ptr::null_mut__;
        v55 = *(&mut v56[1] as *mut u32);
        a2 = (v55 as u64) as *mut [u8; 16];
        v25[0] = v28;
        if v55 < (v9 as u32) {
          /* kuna: unstructured goto to label_102293784 */ panic!("kuna: unstructured goto to label_102293784");
        }
        if v55 == 0x20 {
          v19 = v58;
          v60._0_16_ = __RNvNtCs8Mbv00yxnRz_4core6result13unwrap_failed(_called__Result::unwrap____on_an__Err__valueassertion_failed__self_is_char_boundary_new_len_Expected_tool_id_and_argumentsNarrow_the_query_or_filter_by_server_if_matches_were_omitted_Tool_metadata_serializes_,0x2b,&mut v19,0x10961bd78,0x10961bdd0);
          v33 = SUB168(v60._0_16_,8);
          v49 = SUB168(v60._0_16_,0);
// label_1022938ac:
          __RNvNtCs8Mbv00yxnRz_4core9panicking18panic_bounds_check(v49,v33,0x1096182a0);
          v33 = v34;
          v42 = v44;
          __RNvNtCs8Mbv00yxnRz_4core9panicking18panic_bounds_check(v42,v33,0x1096182b8);
        }
        memmove(&mut v56[*v28 as i64 + 3],&mut v56[*v28 as i64 + 2],(a2 as i64 - v28 as i64) * 8);
        v56[*v28 as i64 + 2] = v58 as i64;
        *(&mut v56[1] as *mut u32) = v55 + 1;
      }
      v56 = __RNvXs2_NtCs2EvyNBZUBuT_17delta_collections9allocatorINtB5_7ArcNodeINtNtB7_12cow_hash_map14CowHashMapNodeNtNtCs4z3ic4TTpvl_5bytes5bytes5BytesNtNtCs3D23YHuNlAj_7deltadb7history9MapValuesNtB5_12ArcAllocatorEEINtB5_4NodeB12_E8make_mutCs9gzNNEMJy83_12delta_runner(&mut v56[*v28 as i64 + 2]) as *mut i64;
      v57 = (v57 as i64 + 1) as *mut i64;
      v47 += 5;
      v30 = v58;
    }
    if *v56 != 1 {
      v29 = v56[2] as *mut i64;
      v27 = v56[3];
      if v27 != 0 {
        v35 = v27 * 0x70;
        v32 = v29;
        loop {
          if (v32[2] == v49 && (v31 = v32[1] as *mut (), memcmp(v31,v18,v49) == 0)) {
            /* kuna: unstructured goto to label_1022931d4 */ panic!("kuna: unstructured goto to label_1022931d4");
          }
          v32 = &mut v32[0xe];
          v35 -= 0x70;
          if !(v35 != 0) {
            break;
          }
        }
      }
      v19 = v23;
      v20 = v76;
      v90 = v77 as *mut *mut [u8; 16];
      v91 = v78 as *mut *const ();
      v93 = v87._0_8_;
      v94 = v87._8_8_;
      v95 = v88._0_8_;
      v96 = v88._8_8_;
      v97 = v89;
      v24 = CONCAT44(v79,v21);
      v12[8] = v80;
      v12._0_8_ = v24;
      v12._9_4_ = v81;
      v12._13_3_ = v82 as [u8; 3];
      v14._1_4_ = v83;
      v14[0] = v82._3_1_;
      v14._5_4_ = v84;
      v14._9_4_ = v85;
      v14._13_3_ = v86;
      v92 = SUB168(v12._0_16_,8);
      if v27 == v56[1] {
        __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map12HashMapEntryINtNtCs3D23YHuNlAj_7deltadb4seal17SealedIntervalKeyNtNtB1V_5delta7DeltaIdENtNtBR_5btree11BTreeNodeIdEE8grow_oneB1V_(&mut v56[1]);
        v29 = v56[2] as *mut i64;
      }
      v29 = &mut v29[v27 * 0xe];
      v29[6] = v14._0_8_;
      v29[7] = v14._8_8_;
      v29[8] = v93;
      v29[9] = v94;
      v29[10] = v95;
      v29[0xb] = v96;
      v29[0xc] = v97;
      *v29 = v19 as i64;
      v29[1] = v20 as i64;
      v29[2] = v90 as i64;
      v29[3] = v91 as i64;
      v29[4] = v24;
      v29[5] = v92 as i64;
      *(&mut v29[0xd] as *mut u32) = v55;
      v56[3] = v27 + 1;
      return;
    }
    v51 = &mut v56[1];
    v48 = v56[0x39];
    v59 = &mut v56[2] as *mut u64;
    v29 = v51;
    if 5 <= v48 {
      v29 = *v51 as *mut i64;
    }
    v27 = 0x1c8;
    v41 = &mut v56[0x39] as *mut u64;
    if 5 <= v48 {
      v27 = 0x10;
      v41 = v59;
    }
    if *((v56 as i64 + v27) as *mut i64) != 0 {
      v27 = *((v56 as i64 + v27) as *mut i64) * 0x70;
      v32 = v29;
      loop {
        if (v32[2] == v49 && (v31 = v32[1] as *mut (), memcmp(v31,v18,v49) == 0)) {
// label_1022931d4:
          v27 = v32[4];
          v43 = v32[5];
          v35 = v32[8];
          v3 = v32[9];
          v50 = v32[10];
          v4 = v32[0xb];
          v48 = v32[0xc];
          v32[0xc] = v89;
          v32[8] = v87._0_8_;
          v32[9] = v87._8_8_;
          v32[10] = v88._0_8_;
          v32[0xb] = v88._8_8_;
          v10._4_4_ = v79;
          v10._0_4_ = v21;
          v10[8] = v80;
          v10._9_4_ = v81;
          v10._13_3_ = v82 as [u8; 3];
          v13._1_4_ = v83;
          v13[0] = v82._3_1_;
          v13._5_4_ = v84;
          v13._9_4_ = v85;
          v13._13_3_ = v86;
          *(&mut v32[4] as *mut [u8; 16]) = v10._0_16_;
          *(&mut v32[6] as *mut [u8; 16]) = v13._0_16_;
          (**(v23[2] as *mut *mut *const ()))(v78,v18,v49);
          if 2 <= v48 {
            if v43 != 0 {
              v54 = (v27 + 0x38) as *mut u64;
              loop {
                (**((v54[-3] + 0x20) as *mut *mut *const ()))(*v54,v54[-2],v54[-1]);
                v54 = &mut v54[8];
                v43 -= 1;
                if !(v43 != 0) {
                  break;
                }
              }
            }
            __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v27,v48 << 6,8);
            return;
          }
          if v48 != 0 {
            (**((v35 + 0x20) as *mut *mut *const ()))(v4,v3,v50);
            return;
          }
          return;
        }
        v32 = &mut v32[0xe];
        v27 -= 0x70;
        if !(v27 != 0) {
          break;
        }
      }
    }
    if (v48 <= 4 || (*v59 <= 0x1f)) {
      v19 = v23;
      v20 = v76;
      v90 = v77 as *mut *mut [u8; 16];
      v91 = v78 as *mut *const ();
      v93 = v87._0_8_;
      v94 = v87._8_8_;
      v95 = v88._0_8_;
      v96 = v88._8_8_;
      v97 = v89;
      v24 = CONCAT44(v79,v21);
      v11[8] = v80;
      v11._0_8_ = v24;
      v11._9_4_ = v81;
      v11._13_3_ = v82 as [u8; 3];
      v14._1_4_ = v83;
      v14[0] = v82._3_1_;
      v14._5_4_ = v84;
      v14._9_4_ = v85;
      v14._13_3_ = v86;
      if 5 <= v48 { // branch-flip
        v49 = v48;
        v48 = *v59;
      }
      else {
        v49 = 4;
      }
      v92 = SUB168(v11._0_16_,8);
      if v48 != v49 { // branch-flip
        v59 = v41;
      }
      else {
        __RNvMsd_CsbBzRLphz2l6_8smallvecINtB5_8SmallVecAINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map12HashMapEntryNtNtCs4z3ic4TTpvl_5bytes5bytes5BytesNtNtCs3D23YHuNlAj_7deltadb7history9MapValuesEj4_E21reserve_one_uncheckedCs9gzNNEMJy83_12delta_runner(v51);
        v29 = *v51 as *mut i64;
        v48 = *v59;
      }
      v29 = &mut v29[v48 * 0xe];
      v29[2] = v90 as i64;
      v29[3] = v91 as i64;
      v29[4] = v24;
      v29[5] = v92 as i64;
      *v29 = v19 as i64;
      v29[1] = v20 as i64;
      v29[0xc] = v97;
      v29[8] = v93;
      v29[9] = v94;
      v29[10] = v95;
      v29[0xb] = v96;
      v29[6] = v14._0_8_;
      v29[7] = v14._8_8_;
      *(&mut v29[0xd] as *mut u32) = v55;
      *v59 = *v59 + 1;
      return;
    }
    __RNvMsk_NtCs2EvyNBZUBuT_17delta_collections12cow_hash_mapINtB5_10CowHashMapNtNtCs4z3ic4TTpvl_5bytes5bytes5BytesNtNtCs3D23YHuNlAj_7deltadb7history9MapValuesNtNtB7_9allocator12ArcAllocatorE15split_leaf_nodeB1O_(v56,&mut v23,&mut v21,v52,v57); // return-dupe
    return;
  }
// label_1022937f8:
  __RNvNtCs8Mbv00yxnRz_4core6option13unwrap_failed(0x10961be78);
  v52 = a2;
  __RNvMsk_NtCs2EvyNBZUBuT_17delta_collections12cow_hash_mapINtB5_10CowHashMapNtNtCs4z3ic4TTpvl_5bytes5bytes5BytesNtNtCs3D23YHuNlAj_7deltadb7history9MapValuesNtNtB7_9allocator12ArcAllocatorE15split_leaf_nodeB1O_(v56,&mut v23,&mut v21,v52,v57);
  return;
}