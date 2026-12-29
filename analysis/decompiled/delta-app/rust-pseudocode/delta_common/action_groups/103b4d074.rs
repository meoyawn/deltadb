// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <delta_common::action_groups::ActionGroupTitleMaterializer>::new
// Address: 0x103b4d074; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMs4_NtCs5yj3heXl1W2_12delta_common13action_groupsNtB5_28ActionGroupTitleMaterializer3new(mut a0: *mut (), mut a1: u64)
{
  let mut v1: [u8; 16]; // d0 | q0 | stack - 0x148 | stack - 0x150 | stack - 0x188 | stack - 0xc0 | stack - 0xc8 | x20
  let mut v2: u32; // stack - 0x3400 | stack - 0x6620 | w8
  let mut v3: [u8; 1104]; // stack - 0x79a0
  let mut v4: [u8; 1264]; // stack - 0x7550
  let mut v5: [u8; 8]; // stack - 0x6638 | w8
  let mut v6: u64; // d0 | stack - 0xf0 | x24 | x8
  let mut v7: u64; // d0 | stack - 0x170 | stack - 0xe8
  let mut v8: [u8; 16]; // stack - 0x66d0
  let mut v9: [u8; 8]; // stack - 0x66c0
  let mut v10: [u8; 128]; // stack - 0x33e8
  let mut v11: [u8; 1256]; // stack - 0x6bc0
  let mut v12: [u8; 16]; // q1 | stack - 0x6608
  let mut v13: [i64; 77]; // stack - 0x6588
  let mut v14: [u64; 1508]; // stack - 0x6320
  let mut v15: [i64; 77]; // stack - 0x3368
  let mut v16: [u64; 1505]; // stack - 0x3100
  let mut v17: i64; // x19
  let mut v18: *mut u64; // stack - 0x188 | stack - 0xc8 | x20
  let mut v19: u64; // stack - 0x198 | stack - 0xd8 | x21
  let mut v20: u64; // stack - 0x1a0 | stack - 0xe0 | x22
  let mut v21: u64; // stack - 0x190 | stack - 0xd0 | x23
  let mut v22: u64; // stack - 0x1b0 | stack - 0xf0 | x24
  let mut v23: u64; // stack - 0x1a8 | stack - 0xe8 | x25
  let mut v24: u64; // stack - 0x7060
  let mut v25: i64; // stack - 0x66d8 | x8
  let mut v26: u64; // q0 | stack - 0x6630 | stack - 0x66b8
  let mut v27: u64; // d1 | stack - 0x6628 | stack - 0x66b0
  let mut v28: [u8; 16]; // q0 | stack - 0x6618 | stack - 0x66a0
  let mut v29: [u8; 16]; // q1 | stack - 0x6608 | stack - 0x6690
  let mut v30: u64; // d0 | stack - 0x65f8 | stack - 0x6680
  let mut v31: u64; // q0 | stack - 0x65f0 | stack - 0x6678
  let mut v32: u64; // d1 | stack - 0x65e8 | stack - 0x6670
  let mut v33: u64; // q1 | stack - 0x65e0 | stack - 0x6668
  let mut v34: u64; // d0 | stack - 0x65d8 | stack - 0x6660
  let mut v35: u64; // q0 | stack - 0x65d0 | stack - 0x6658
  let mut v36: u64; // d1 | stack - 0x65c8 | stack - 0x6650
  let mut v37: u64; // q1 | stack - 0x65c0 | stack - 0x6648
  let mut v38: u64; // q0 | stack - 0x6630
  let mut v39: u64; // d1 | stack - 0x6628
  let mut v40: u32; // stack - 0x6620 | w8
  let mut v41: [u8; 16]; // q0 | stack - 0x6618
  let mut v42: u64; // d0 | stack - 0x65f8
  let mut v43: u64; // q0 | stack - 0x65f0
  let mut v44: u64; // d1 | stack - 0x65e8
  let mut v45: u64; // q1 | stack - 0x65e0
  let mut v46: u64; // d0 | stack - 0x65d8
  let mut v47: u64; // q0 | stack - 0x65d0
  let mut v48: u64; // d1 | stack - 0x65c8
  let mut v49: u64; // q1 | stack - 0x65c0
  let mut v50: u64; // stack - 0x65b8 | stack - 0x79b0 | x1
  let mut v51: u32; // stack - 0x3400 | w8
  let mut v52: u64; // stack - 0x1f8 | x8
  let mut v53: i64; // stack - 0x1f0 | x8
  let mut v54: u64; // stack - 0x1e8
  let mut v55: u64; // stack - 0x1e0
  let mut v56: u64; // stack - 0x1d8
  let mut v57: u64; // stack - 0x1b0 | stack - 0xf0 | x24 | x8
  let mut v58: u64; // d0 | stack - 0x170 | stack - 0x1a8 | stack - 0xe8 | x25 | x8
  let mut v59: u64; // q0 | stack - 0x168 | stack - 0x1a0 | stack - 0xe0 | x22
  let mut v60: u64; // d1 | stack - 0x160 | stack - 0x198 | stack - 0xd8 | x21
  let mut v61: u64; // q1 | stack - 0x158 | stack - 0x190 | stack - 0xd0 | x23
  let mut v62: u64; // q0 | stack - 0x168 | stack - 0xe0
  let mut v63: u64; // d1 | stack - 0x160 | stack - 0xd8
  let mut v64: u64; // q1 | stack - 0x158 | stack - 0xd0
  let mut v65: *mut u64; // d0 | stack - 0x150 | stack - 0xc8
  let mut v66: u64; // q0 | stack - 0x148 | stack - 0xc0
  let mut v67: u64; // d0 | q0 | stack - 0xe8 | x25
  let mut v68: u64; // d1 | q0 | stack - 0xe0 | x22
  let mut v69: u64; // d1 | q1 | stack - 0xd8 | x21
  let mut v70: u64; // d2 | q1 | stack - 0xd0 | x23
  let mut v71: *mut u64; // d0 | q2 | stack - 0xc8 | x20
  let mut v72: u64; // d3 | q0 | stack - 0xc0
  let mut v73: u64; // q3 | stack - 0xb8
  let mut v74: [u8; 16]; // q0 | stack - 0xb0
  let mut v75: [u8; 16]; // q1 | stack - 0xa0
  let mut v76: [u8; 16]; // q2 | stack - 0x90
  let mut v77: [u8; 16]; // q3 | stack - 0x80
  
  v24 = 0;
  __RNvMsF_Csd3o7nXBhynO_6threadNtB5_6Thread19transcript_snapshot(v3);
  __RNvMs2_NtCs5yj3heXl1W2_12delta_common13action_groupsNtB5_16ActionGroupIndex5empty(v4,a1,0);
  __RNvNtCs5yj3heXl1W2_12delta_common13action_groups31latest_assistant_response_start(v5,v3,__RNvMsB_NtCs3D23YHuNlAj_7deltadb6clientNtB5_14BufferSnapshot3len(v3));
  if v5[0] != 0xff {
    v30 = v42;
    v31 = v43;
    v32 = v44;
    v33 = v45;
    v34 = v46;
    v35 = v47;
    v36 = v48;
    v37 = v49;
    v26 = v38;
    v27 = v39;
    v28._0_16_ = v41._0_16_;
    v29._0_16_ = v12._0_16_;
    __RNvMs8_NtCsd3o7nXBhynO_6thread16transcript_indexNtB5_14ThreadSnapshot24turns_starting_at_offset(v5,v3,v50);
    v22 = v57;
    if v57 == 0xfffffffffffffffe {
      /* kuna: unstructured goto to label_103b4d190 */ panic!("kuna: unstructured goto to label_103b4d190");
    }
// label_103b4d174:
    v57 = 0xfffffffffffffffe;
    if v22 != 0xffffffffffffffff {
      v18 = v1._0_8_;
      v19 = v60;
      v20 = v59;
      v21 = v61;
      v23 = v58;
      loop {
        __RINvYINtNtNtNtCs8Mbv00yxnRz_4core4iter7sources7from_fn6FromFnNCINvMs8_NtCsd3o7nXBhynO_6thread16transcript_indexNtB16_14ThreadSnapshot44effective_transcript_boundaries_from_cursorsNtB16_10SeekPrefixE0ENtNtNtBa_6traits8iterator8Iterator8try_folduNCINvNvB3c_8find_map5checkTRNtNtCs3D23YHuNlAj_7deltadb13buffer_anchor12BufferAnchorNtNtB18_15message_segment21TranscriptSegmentKindjETB4l_NtB18_4RolejEQNCNvB12_27turn_boundaries_from_offset0E0INtNtNtBc_3ops12control_flow11ControlFlowB63_EECs5yj3heXl1W2_12delta_common(&mut v6,v5);
        if v6 != 0xffffffffffffffff {
          v7 = v67;
          v62 = v68;
          v63 = v69;
          v64 = v70;
          v65 = v71;
          v66 = v72;
        }
        v57 = v6;
        v58 = v7;
        v59 = v62;
        v60 = v63;
        v61 = v64;
        v1._8_8_ = v66;
        v1._0_8_ = v65;
        loop {
          if v22 != 1 {
            if v22 != 0 {
              (**((v23 + 0x20) as *mut *mut *const ()))(v21,v20,v19);
            }
            /* kuna: unstructured goto to label_103b4d2a0 */ panic!("kuna: unstructured goto to label_103b4d2a0");
          }
          if v25 != 0 {
            __RNvNtCs8Mbv00yxnRz_4core4cell22panic_already_borrowed(0x109767080); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
          }
          v25 = -1;
          v6 = *v18;
          v67 = v18[1];
          v68 = v18[2];
          v69 = v18[3];
          v70 = v18[4];
          v71 = v18[5] as *mut u64;
          v72 = v18[6];
          v73 = v18[7];
          v74._0_16_ = *(&mut v18[8] as *mut [u8; 16]);
          v75._0_16_ = *(&mut v18[10] as *mut [u8; 16]);
          v76._0_16_ = *(&mut v18[0xc] as *mut [u8; 16]);
          v77._0_16_ = *(&mut v18[0xe] as *mut [u8; 16]);
          __RNvMsk_NtCs2EvyNBZUBuT_17delta_collections12cow_hash_mapINtB5_10CowHashMapNtNtCs3D23YHuNlAj_7deltadb13buffer_anchor12BufferAnchorB1a_NtNtB7_9allocator11RcAllocatorE6insertCs5yj3heXl1W2_12delta_common(&mut v7,v8,&mut v6,v9);
          v25 += 1;
          v22 = v57;
          if v57 != 0xfffffffffffffffe {
            /* kuna: unstructured goto to label_103b4d174 */ panic!("kuna: unstructured goto to label_103b4d174");
          }
// label_103b4d190:
          v57 = 0xfffffffffffffffe;
          __RINvYINtNtNtNtCs8Mbv00yxnRz_4core4iter7sources7from_fn6FromFnNCINvMs8_NtCsd3o7nXBhynO_6thread16transcript_indexNtB16_14ThreadSnapshot44effective_transcript_boundaries_from_cursorsNtB16_10SeekPrefixE0ENtNtNtBa_6traits8iterator8Iterator8try_folduNCINvNvB3c_8find_map5checkTRNtNtCs3D23YHuNlAj_7deltadb13buffer_anchor12BufferAnchorNtNtB18_15message_segment21TranscriptSegmentKindjETB4l_NtB18_4RolejEQNCNvB12_27turn_boundaries_from_offset0E0INtNtNtBc_3ops12control_flow11ControlFlowB63_EECs5yj3heXl1W2_12delta_common(&mut v6,v5);
          if v6 == 0xffffffffffffffff {
            /* kuna: unstructured goto to label_103b4d2a0 */ panic!("kuna: unstructured goto to label_103b4d2a0");
          }
          v18 = v71;
          v19 = v69;
          v20 = v68;
          v21 = v70;
          v22 = v6;
          v23 = v67;
          if !(v57 != 0xfffffffffffffffe) {
            break;
          }
        }
      }
    }
// label_103b4d2a0:
    v2 = v40;
    if v40 != 0 {
      v17 = 0;
      v40 = 0;
      loop {
        if v12[v17] != 0xff {
          (**((*((v13 as i64 + v17) as *mut i64) + 0x20) as *mut *mut *const ()))(*((v13 as i64 + v17 + 0x18) as *mut u64),*((v13 as i64 + v17 + 8) as *mut u64),*((v13 as i64 + v17 + 0x10) as *mut u64));
        }
        if *((v14 as i64 + v17) as *mut u64) != 0xffffffffffffffff && 2 <= *((v14 as i64 + v17) as *mut u64) {
          (**((*((v14 as i64 + v17 + 8) as *mut i64) + 0x20) as *mut *mut *const ()))(*((v14 as i64 + v17 + 0x20) as *mut u64),*((v14 as i64 + v17 + 0x10) as *mut u64),*((v14 as i64 + v17 + 0x18) as *mut u64));
        }
        v17 += 800;
        if !(v2 as u64 * 800 - v17 != 0) {
          break;
        }
      }
    }
    v2 = v51;
    if v52 != 0xffffffffffffffff && 1 < v52 {
      (**((v53 + 0x20) as *mut *mut *const ()))(v56,v54,v55);
      v2 = v51;
    }
    v51 = v2;
    if v2 != 0 {
      v17 = 0;
      v51 = 0;
      loop {
        if v10[v17] != 0xff {
          (**((*((v15 as i64 + v17) as *mut i64) + 0x20) as *mut *mut *const ()))(*((v15 as i64 + v17 + 0x18) as *mut u64),*((v15 as i64 + v17 + 8) as *mut u64),*((v15 as i64 + v17 + 0x10) as *mut u64));
        }
        if *((v16 as i64 + v17) as *mut u64) != 0xffffffffffffffff && 2 <= *((v16 as i64 + v17) as *mut u64) {
          (**((*((v16 as i64 + v17 + 8) as *mut i64) + 0x20) as *mut *mut *const ()))(*((v16 as i64 + v17 + 0x20) as *mut u64),*((v16 as i64 + v17 + 0x10) as *mut u64),*((v16 as i64 + v17 + 0x18) as *mut u64));
        }
        v17 += 800;
        if !(v2 as u64 * 800 - v17 != 0) {
          break;
        }
      }
    }
    if v57 <= 0xfffffffffffffffd && 1 < v57 {
      (**((v58 + 0x20) as *mut *mut *const ()))(v61,v59,v60);
    }
    __RNvMs2_NtCs5yj3heXl1W2_12delta_common13action_groupsNtB5_16ActionGroupIndex16rebuild_response(v4,v9,v50,v3);
  }
  __RNvMs0_NtCsd3o7nXBhynO_6thread16transcript_indexNtB5_17TranscriptChanges7consume(v5,v11);
  __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsd3o7nXBhynO_6thread16transcript_index16TranscriptChangeECs5yj3heXl1W2_12delta_common(v5);
  memcpy(a0,v4,0xe90);
  __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsd3o7nXBhynO_6thread16transcript_index14ThreadSnapshotECs5yj3heXl1W2_12delta_common(v3);
  return;
}
