// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: delta_headless::commit_and_seal_trailing_user_messages
// Address: 0x10192a2e0; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvCsltTK35yF6pL_14delta_headless38commit_and_seal_trailing_user_messages(mut a0: *mut [u8; 16], mut a1: u64, mut a2: *mut (), mut a3: u64) // return-dupe x3
{
  let mut v1: [u8; 16]; // q0 | stack - 0x6d8 | stack - 0x6e0
  let mut v2: i64; // stack - 0x6d8 | x23
  let mut v3: u64; // stack - 0x6d0 | x22
  let mut v4: i64; // stack - 0x6e0 | x8
  let mut v5: [u8; 1104]; // stack - 0x6c8
  let mut v6: u64; // stack - 0x177 | stack - 0x268 | stack - 0x278 | w8 | w9 | x2 | x20
  let mut v7: u8; // stack - 0x178 | stack - 0x278 | w8
  let mut v8: [u8; 21]; // stack - 0x75
  let mut v9: *mut (); // stack - 0x270 | x0 | x25 | x9
  let mut v10: u64; // x0 | x26
  let mut v11: i64; // x27
  let mut v12: i64; // stack - 0x6d8 | x23
  let mut v13: i64; // stack - 0x6d0 | x22 | x8
  let mut v14: *mut (); // stack - 0x270 | x0 | x25 | x9
  let mut v15: u64; // d0 | stack - 0x268 | stack - 0x278 | x2 | x20
  let mut v16: u64; // q0 | stack - 0x260
  let mut v17: u64; // d1 | stack - 0x258
  let mut v18: u64; // q1 | stack - 0x250
  let mut v19: [u8; 16]; // q1 | stack - 0x248
  let mut v20: [u8; 16]; // q0 | stack - 0x238
  let mut v21: u64; // d0 | stack - 0x228
  let mut v22: u64; // q0 | stack - 0x220
  let mut v23: u64; // d1 | stack - 0x218
  let mut v24: u64; // q1 | stack - 0x210
  let mut v25: u64; // d1 | stack - 0x208
  let mut v26: u64; // q1 | stack - 0x200
  let mut v27: u64; // d0 | stack - 0x1f8
  let mut v28: u64; // q0 | stack - 0x1f0
  let mut v29: u64; // d0 | stack - 0x1e8
  let mut v30: u64; // q0 | stack - 0x1e0
  let mut v31: u64; // d1 | stack - 0x1d8
  let mut v32: u64; // q1 | stack - 0x1d0
  let mut v33: u64; // d1 | stack - 0x1c8
  let mut v34: u64; // q1 | stack - 0x1c0
  let mut v35: u64; // d0 | stack - 0x1b8
  let mut v36: u64; // q0 | stack - 0x1b0
  let mut v37: u64; // d0 | stack - 0x1a8
  let mut v38: u64; // q0 | stack - 0x1a0
  let mut v39: u64; // d1 | stack - 0x198
  let mut v40: u64; // q1 | stack - 0x190
  let mut v41: u64; // d0 | stack - 0x188
  let mut v42: u64; // q0 | stack - 0x180
  let mut v43: u32; // stack - 0x177 | stack - 0x277 | w9
  let mut v44: [u8; 3]; // stack - 0x173
  let mut v45: i64; // stack - 0x170
  let mut v46: u64; // d0 | stack - 0x168 | stack - 0x268
  let mut v47: u64; // q0 | stack - 0x160 | stack - 0x260
  let mut v48: u64; // d1 | stack - 0x158 | stack - 0x258
  let mut v49: u64; // q1 | stack - 0x150 | stack - 0x250
  let mut v50: [u8; 16]; // q1 | stack - 0x148 | stack - 0x248
  let mut v51: [u8; 16]; // q0 | stack - 0x138 | stack - 0x238
  let mut v52: u64; // d0 | stack - 0x128 | stack - 0x228
  let mut v53: u64; // q0 | stack - 0x120 | stack - 0x220
  let mut v54: u64; // d1 | stack - 0x118 | stack - 0x218
  let mut v55: u64; // q1 | stack - 0x110 | stack - 0x210
  let mut v56: u64; // d1 | stack - 0x108 | stack - 0x208
  let mut v57: u64; // q1 | stack - 0x100 | stack - 0x200
  let mut v58: u64; // d0 | stack - 0x1f8 | stack - 0xf8
  let mut v59: u64; // q0 | stack - 0x1f0 | stack - 0xf0
  let mut v60: u64; // d0 | stack - 0x1e8 | stack - 0xe8
  let mut v61: u64; // q0 | stack - 0x1e0 | stack - 0xe0
  let mut v62: u64; // d1 | stack - 0x1d8 | stack - 0xd8
  let mut v63: u64; // q1 | stack - 0x1d0 | stack - 0xd0
  let mut v64: u64; // d1 | stack - 0x1c8 | stack - 0xc8
  let mut v65: u64; // q1 | stack - 0x1c0 | stack - 0xc0
  let mut v66: u64; // d0 | stack - 0x1b8 | stack - 0xb8
  let mut v67: u64; // q0 | stack - 0x1b0 | stack - 0xb0
  let mut v68: u64; // d0 | stack - 0x1a8 | stack - 0xa8
  let mut v69: u64; // q0 | stack - 0x1a0 | stack - 0xa0
  let mut v70: u64; // d1 | stack - 0x198 | stack - 0x98
  let mut v71: u64; // q1 | stack - 0x190 | stack - 0x90
  let mut v72: u64; // d0 | stack - 0x188 | stack - 0x88
  let mut v73: u64; // q0 | stack - 0x180 | stack - 0x80
  
  v4 = 0;
  __RNvMsF_Csd3o7nXBhynO_6threadNtB5_6Thread29trailing_user_message_anchors(&mut v4);
  v3 = v13;
  if v13 == 0 {
    v10 = __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error3msgReECsltTK35yF6pL_14delta_headless(_the_thread_has_no_trailing_user_messages_to_sendassertion_failed__k____self_len__fragment_indexes_require_parent_trackingdestination_and_source_slices_have_different_lengths_,0x30);
    *(*a0 as *mut u64) = 0xffffffffffffffff;
    *(&mut (*a0)[8] as *mut u64) = v10;
    if v4 == 0 {
      return;
    }
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v12,v4 << 7,8); // return-dupe
    return;
  }
  __RNvMsF_Csd3o7nXBhynO_6threadNtB5_6Thread19transcript_snapshot(v5,a1);
  v2 = v12;
  v11 = v3 << 7;
  loop {
    v11 -= 0x80;
    __RNvMsF_Csd3o7nXBhynO_6threadNtB5_6Thread28trim_message_edge_whitespace(a1,v5,v11 + v2);
    if !(v11 != 0) {
      break;
    }
  }
  __RNvMsF_Csd3o7nXBhynO_6threadNtB5_6Thread34prepare_trailing_user_message_seal(&mut v6,a1,v2,v3);
  if v6 as u8 != 0xff { // branch-flip
    v44 = (v6 >> 0x28) as [u8; 3];
    v68 = v37;
    v69 = v38;
    v70 = v39;
    v71 = v40;
    v72 = v41;
    v73 = v42;
    v60 = v29;
    v61 = v30;
    v62 = v31;
    v63 = v32;
    v64 = v33;
    v65 = v34;
    v66 = v35;
    v67 = v36;
    v52 = v21;
    v53 = v22;
    v54 = v23;
    v55 = v24;
    v56 = v25;
    v57 = v26;
    v58 = v27;
    v59 = v28;
    v46 = v15;
    v47 = v16;
    v48 = v17;
    v49 = v18;
    v50._0_16_ = v19._0_16_;
    v51._0_16_ = v20._0_16_;
    v7 = v6 as u8;
    v45 = v14 as i64;
    v43 = v6._1_4_;
    v9 = __RNvMsF_Csd3o7nXBhynO_6threadNtB5_6Thread42commit_prepared_trailing_user_message_seal(a1,&mut v7) as i64;
    if v9 == core::ptr::null_mut__ {
      __RNvMsF_Csd3o7nXBhynO_6threadNtB5_6Thread8actor_id(v8,a1);
      if 0 <= (a3 as i64) { // branch-flip
        if a3 == 0 {
          v9 = 0x1 as *mut ();
// label_10192a430:
          v6 = a3;
          v14 = v9;
          v15 = a3;
          __RINvMsF_Csd3o7nXBhynO_6threadNtB6_6Thread20commit_user_messagesNtNtCshxvaOLs88l5_5alloc6string6StringECsltTK35yF6pL_14delta_headless(a1,v2,v3,v8,&mut v6);
          v1._8_8_ = v12;
          v1._0_8_ = v4;
          *a0 = v1._0_16_;
          *(a0[1] as *mut i64) = v13;
          __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsd3o7nXBhynO_6thread16transcript_index14ThreadSnapshotECsltTK35yF6pL_14delta_headless(v5);
          return;
        }
        __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
        v10 = 1;
        v9 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(a3,1) as *mut ();
        if v9 != core::ptr::null_mut__ {
          memcpy(v9,a2,a3);
          /* kuna: unstructured goto to label_10192a430 */ panic!("kuna: unstructured goto to label_10192a430");
        }
      }
      else {
        v10 = 0;
      }
      __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(v10,a3);
      v9 = v14; // crossjump-dupe
    }
  }
  else {
    v9 = v14;
  }
  *(*a0 as *mut u64) = 0xffffffffffffffff;
  *(&mut (*a0)[8] as *mut *mut ()) = v9;
  __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsd3o7nXBhynO_6thread16transcript_index14ThreadSnapshotECsltTK35yF6pL_14delta_headless(v5);
  if v4 == 0 {
    return;
  }
  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v12,v4 << 7,8);
  return;
}
