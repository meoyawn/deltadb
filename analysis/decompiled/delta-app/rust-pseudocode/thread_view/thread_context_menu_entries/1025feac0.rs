// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: thread_view::thread_context_menu_entries
// Address: 0x1025feac0; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvCs8IpwkmZUuEM_11thread_view27thread_context_menu_entries(mut a0: *mut i64, mut a1: u64, mut a2: u64, mut a3: u64, mut a4: i32, mut a5: u64, mut a6: *mut (), mut a7: u64, mut a8: *mut (), mut a9: u64)
{
  let mut v1: *mut u8; // x0 | x8 | x9
  let mut v2: [u8; 16]; // d1 | q1 | stack - 0x157 | stack - 0x15f | stack - 0x268 | stack - 0x270
  let mut v3: [u8; 16]; // q0 | q1 | q8 | stack - 0x1de | stack - 0x1df | stack - 0x1e8
  let mut v4: [u8; 16]; // q0 | stack - 0x187 | stack - 0x188 | stack - 0x18f | stack - 0x190
  let mut v5: [u8; 16]; // q0 | stack - 0x187 | stack - 0x188 | stack - 0x18f | stack - 0x190 | stack - 0x1c0
  let mut v6: [u8; 16]; // q0 | stack - 0x187 | stack - 0x188 | stack - 0x18f | stack - 0x190
  let mut v7: i64; // x27
  let mut v8: [u8; 16]; // d0 | q0 | stack - 0x160 | stack - 0x168 | stack - 0x16f | stack - 0x280
  let mut v9: [u8; 16]; // q0 | stack - 0x118 | stack - 0x11f | stack - 0x120
  let mut v10: [u8; 16]; // q1 | stack - 0x105 | stack - 0x106 | stack - 0x108 | stack - 0x110
  let mut v11: u64; // stack + 0x0 | x23
  let mut v12: u8; // stack - 0x190 | w19
  let mut v13: u64; // d0 | stack - 0x218
  let mut v14: i64; // d0 | stack - 0x1d8 | x8
  let mut v15: u8; // stack - 0x160
  let mut v16: u8; // stack - 0x120
  let mut v17: u64; // x0 | x21 | x27
  let mut v18: *mut u64; // stack - 0x1d0 | x0 | x8
  let mut v19: *mut struct_120; // x0 | x26
  let mut v20: u64; // q0 | x0 | x1 | x24
  let mut v21: u64; // d1 | x0 | x25
  let mut v22: i64; // x1
  let mut v23: i64; // stack - 0x1c8 | x1 | x19 | x22 | x26 | x28
  let mut v24: *mut *const (); // pc | x8
  let mut v25: i32; // w19
  let mut v26: *mut u8; // x19
  let mut v27: u8; // w27
  let mut v28: [u8; 16]; // q0 | q8
  let mut v29: u64; // q1
  let mut v30: u64; // d0 | stack - 0x2a0
  let mut v31: u64; // q0 | stack - 0x298
  let mut v32: u64; // d1 | stack - 0x290
  let mut v33: u64; // q1 | stack - 0x288
  let mut v34: u64; // d1 | stack - 0x15f | stack - 0x270
  let mut v35: u64; // q1 | stack - 0x157 | stack - 0x268
  let mut v36: u64; // d0 | stack - 0x260
  let mut v37: u64; // q0 | stack - 0x258
  let mut v38: u64; // d1 | stack - 0x250
  let mut v39: u64; // q1 | stack - 0x248
  let mut v40: u64; // d0 | stack - 0x240
  let mut v41: [u8; 7]; // stack - 0x127 | stack - 0x238
  let mut v42: u8; // stack - 0x120 | stack - 0x231
  let mut v43: [u8; 7]; // stack - 0x11f | stack - 0x230
  let mut v44: u64; // q0 | stack - 0x118 | stack - 0x229
  let mut v45: u64; // q0 | stack - 0x210
  let mut v46: u64; // d1 | stack - 0x208
  let mut v47: u64; // q1 | stack - 0x200
  let mut v48: [u8; 16]; // q0 | stack - 0x1f8
  let mut v49: [u8; 9]; // stack - 0x1e8
  let mut v50: u8; // stack - 0x1df
  let mut v51: [u8; 6]; // stack - 0x1de
  let mut v52: *mut u64; // q0 | stack - 0x1d0 | x0 | x8
  let mut v53: i64; // stack - 0x1c8 | x1 | x19 | x22 | x26 | x8
  let mut v54: u64; // stack - 0x1b0 | x8 | x9
  let mut v55: [u8; 7]; // stack - 0x18f
  let mut v56: u8; // stack - 0x188
  let mut v57: [u8; 7]; // stack - 0x187
  let mut v58: u8; // stack - 0x180
  let mut v59: [u8; 7]; // stack - 0x17f
  let mut v60: u8; // stack - 0x178
  let mut v61: [u8; 7]; // stack - 0x177
  let mut v62: u8; // stack - 0x170
  let mut v63: [u8; 7]; // stack - 0x16f
  let mut v64: u64; // stack - 0x168
  let mut v65: u64; // d1 | stack - 0x15f
  let mut v66: u64; // q1 | stack - 0x157
  let mut v67: [u8; 7]; // stack - 0x14f
  let mut v68: u8; // stack - 0x148
  let mut v69: u8; // stack - 0x147
  let mut v70: u8; // stack - 0x146
  let mut v71: [u8; 5]; // stack - 0x145
  let mut v72: u8; // stack - 0x140
  let mut v73: [u8; 7]; // stack - 0x13f
  let mut v74: u8; // stack - 0x138
  let mut v75: [u8; 7]; // stack - 0x137
  let mut v76: u8; // stack - 0x130
  let mut v77: [u8; 7]; // stack - 0x12f
  let mut v78: u8; // stack - 0x128
  let mut v79: [u8; 7]; // stack - 0x127
  let mut v80: [u8; 7]; // stack - 0x11f
  let mut v81: u64; // q0 | stack - 0x118
  let mut v82: u64; // stack - 0x110
  let mut v83: u16; // stack - 0x108
  let mut v84: u8; // stack - 0x106
  let mut v85: [u8; 5]; // stack - 0x105
  
  v11 = a9;
  if (a2 != 1 || (__RNvMsF_Csd3o7nXBhynO_6threadNtB5_6Thread31can_revert_to_transcript_offset(a1,a3) == 0)) {
    v26 = 0xff as *mut u8;
  }
  else {
    __RNvMsF_Csd3o7nXBhynO_6threadNtB5_6Thread13create_anchor(&mut v12,a1,a3,0);
    v26 = (v12 as u64) as *mut u8;
    if v12 != 0xff {
      v36 = CONCAT17(v68,v67);
      v37 = CONCAT17(v72,CONCAT52(v71,CONCAT11(v70,v69)));
      v38 = CONCAT17(v74,v73);
      v39 = CONCAT17(v76,v75);
      v40 = CONCAT17(v78,v77);
      v41 = v79;
      v43 = v80;
      v42 = v16;
      v44 = v81;
      v30 = CONCAT17(v56,v55);
      v31 = CONCAT17(v58,v57);
      v32 = CONCAT17(v60,v59);
      v33 = CONCAT17(v62,v61);
      v8._7_8_ = v64;
      v8._0_7_ = v63;
      v8[0xf] = v15;
      v34 = v65;
      v35 = v66;
    }
  }
  v17 = (**((a6 as i64 + 0x38) as *mut *mut *const ()))(a5,v11);
  __RNvMs3_CsjU9zNRQX3kr_7editor6NtB5_16ContextMenuEntry7comment(&mut v13);
  v25 = v26 as i32;
  v50 = 0;
  if v25 == 0xff {
    v50 = v17 as u8 ^ 1;
  }
  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
  v18 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x40,8) as *mut u64;
  if v18 != core::ptr::null_mut__ { // branch-flip
    *v18 = v13;
    v18[1] = v45;
    v18[2] = v46;
    v18[3] = v47;
    v3[9] = v50;
    v3._0_9_ = v49;
    v3._10_6_ = v51;
    *(&mut v18[4] as *mut [u8; 16]) = v48._0_16_;
    *(&mut v18[6] as *mut [u8; 16]) = v3._0_16_;
    v14 = 1;
    v52 = v18;
    v53 = 1;
    if v17 & 1 != 0 {
      __RNvMs7_NtCsd3o7nXBhynO_6thread10subthreadsNtB7_6Thread7root_id(v5,a1);
      (**((a8 as i64 + 0x18) as *mut *mut *const ()))(&mut v12,a7,v5,v11);
      v23 = CONCAT71(v55,v12);
      v7 = CONCAT71(v57,v56);
      __RNvMs7_NtCsd3o7nXBhynO_6thread10subthreadsNtB7_6Thread6parent(&mut v12,a1);
      if CONCAT71(v55,v12) != -1 { // branch-flip
        if CONCAT71(v55,v12) == 3 {
          (**((CONCAT71(v57,v56) + 0x20) as *mut *mut *const ()))(CONCAT71(v63,v62),CONCAT71(v59,v58),CONCAT71(v61,v60));
        }
        if v23 != 0 || v7 != 0 { // branch-flip
          v24 = *((a8 as i64 + 0x30) as *mut *mut *const ());
          v27 = (*v24)(a7,v5,v11) ^ 1;
        }
        else {
          v27 = 1;
        }
      }
      else {
        v27 = 0;
      }
      v1 = _Copy_Link_to_SelectionRevert_Conversation_to_HereThis_Agent_ResponseThread_as_ContentThread_as_JSONhttps___openrouter_ai__keys__;
      if a4 == 0 {
        v1 = _Copy_Link_to_This_PositionCopy_Link_to_SelectionRevert_Conversation_to_HereThis_Agent_ResponseThread_as_ContentThread_as_JSONhttps___openrouter_ai__keys__;
      }
      v20 = 0x16;
      if a4 == 0 {
        v20 = 0x1a;
      }
      __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(&mut v12,v1,v20);
      v23 = v53;
      if v53 == v14 {
        __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecNtCsjU9zNRQX3kr_7editor616ContextMenuEntryE8grow_oneBO_(&mut v14);
      }
      v18 = &mut v52[v23 * 8];
      *v18 = 0;
      v18[2] = 1;
      v18[3] = 0x109635eb8;
      v4._1_7_ = v55;
      v4[0] = v12;
      v4[8] = v56;
      v4._9_7_ = v57;
      *(&mut v18[4] as *mut [u8; 16]) = v4._0_16_;
      v18[6] = CONCAT71(v59,v58);
      *(&mut v18[7] as *mut u8) = 0;
      *((v18 as i64 + 0x39) as *mut bool) = v25 == 0xff;
      *((v18 as i64 + 0x3a) as *mut u8) = v27;
      v53 = v23 + 1;
    }
    if v25 != 0xff {
      __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(&mut v12,_Revert_Conversation_to_HereThis_Agent_ResponseThread_as_ContentThread_as_JSONhttps___openrouter_ai__keys__,0x1b);
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v19 = __RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x80,8) as *mut struct_120;
      if v19 == core::ptr::null_mut__ {
        __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x80); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
      }
      v23 = v53;
      *(&mut (*v19).field_0x1[0x40] as *mut u64) = v36;
      *(&mut (*v19).field_0x1[0x48] as *mut u64) = v37;
      *(&mut (*v19).field_0x1[0x50] as *mut u64) = v38;
      *(&mut (*v19).field_0x1[0x58] as *mut u64) = v39;
      *(&mut (*v19).field_0x1[0x60] as *mut u64) = v40;
      *(&mut (*v19).field_0x1[0x68] as *mut u64) = CONCAT17(v42,v41);
      (*v19).field_0x70 = CONCAT71(v43,v42);
      (*v19).field_0x78 = v44;
      *((*v19).field_0x1 as *mut u64) = v30;
      *(&mut (*v19).field_0x1[8] as *mut u64) = v31;
      *(&mut (*v19).field_0x1[0x10] as *mut u64) = v32;
      *(&mut (*v19).field_0x1[0x18] as *mut u64) = v33;
      v2._8_8_ = v35;
      v2._0_8_ = v34;
      *(&mut (*v19).field_0x1[0x20] as *mut u64) = v8._0_8_;
      *(&mut (*v19).field_0x1[0x28] as *mut u64) = v8._8_8_;
      (*v19).field_0x0 = v26 as u8;
      *(&mut (*v19).field_0x1[0x30] as *mut [u8; 16]) = v2._0_16_;
      v5._1_7_ = v55;
      v5[0] = v12;
      v5[8] = v56;
      v5._9_7_ = v57;
      v54 = CONCAT71(v59,v58);
      if v53 == v14 {
        __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecNtCsjU9zNRQX3kr_7editor616ContextMenuEntryE8grow_oneBO_(&mut v14);
      }
      v18 = &mut v52[v23 * 8];
      *v18 = 1;
      v18[1] = 0x109636648;
      v18[2] = v19 as u64;
      v18[3] = 0x109636610;
      *(&mut v18[4] as *mut [u8; 16]) = v5._0_16_;
      v18[6] = v54;
      *(&mut v18[7] as *mut u16) = 0x100;
      *((v18 as i64 + 0x3a) as *mut u8) = 0;
      v53 = v23 + 1;
    }
    if (a2 & 1 != 0 && (__RNvCs8IpwkmZUuEM_11thread_view30agent_response_range_at_offset(&mut v12,a1,a3), CONCAT71(v55,v12) != 0)) {
      __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(&mut v12,_This_Agent_ResponseThread_as_ContentThread_as_JSONhttps___openrouter_ai__keys__,0x13);
      v23 = v53;
      if v53 == v14 {
        __RNvMs4_NtCshxvaOLs88l5_5alloc7raw_vecINtB5_6RawVecNtCsjU9zNRQX3kr_7editor616ContextMenuEntryE8grow_oneBO_(&mut v14);
      }
      v18 = &mut v52[v23 * 8];
      *v18 = 0;
      v18[2] = 1;
      v18[3] = 0x109636680;
      v6._1_7_ = v55;
      v6[0] = v12;
      v6[8] = v56;
      v6._9_7_ = v57;
      *(&mut v18[4] as *mut [u8; 16]) = v6._0_16_;
      v18[6] = CONCAT71(v59,v58);
      *(&mut v18[7] as *mut u16) = 1;
      *((v18 as i64 + 0x3a) as *mut u8) = 0;
      v53 = v23 + 1;
    }
    v26 = &mut v12;
    __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(&mut v15,_Thread_as_ContentThread_as_JSONhttps___openrouter_ai__keys__,0x11);
    __RNvMsB_CskHCSF5ZmGcm_8smol_strNtB5_4Repr3new(&mut v16,_Thread_as_JSONhttps___openrouter_ai__keys__,0xe);
    v59 = 0;
    v58 = 0;
    v63 = 0;
    v62 = 1;
    v64 = 0x1096366b8;
    v69 = 0;
    v68 = 1;
    v70 = 0;
    v73 = 0;
    v72 = 0;
    v77 = 0;
    v76 = 1;
    v79 = 0x1096366;
    v78 = 0xf0;
    v83 = 1;
    v84 = 0;
    v23 = v53;
    if ((v14 - v53) as u64) < 2 {
      /* kuna: unstructured goto to label_1025ff01c */ panic!("kuna: unstructured goto to label_1025ff01c");
    }
  }
  else {
    __RNvNtCshxvaOLs88l5_5alloc5alloc18handle_alloc_error(8,0x40);
    v23 = v22;
// label_1025ff01c:
    __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs8IpwkmZUuEM_11thread_view(&mut v14,v23,2,8,0x40);
  }
  v18 = &mut v52[v53 * 8];
  v20 = *(&mut v26[0x18] as *mut u64);
  v21 = *(&mut v26[0x20] as *mut u64);
  v29 = *(&mut v26[0x28] as *mut u64);
  *v18 = *(&mut v26[0x10] as *mut u64);
  v18[1] = v20;
  v18[2] = v21;
  v18[3] = v29;
  v20 = *(&mut v26[0x38] as *mut u64);
  v21 = *(&mut v26[0x40] as *mut u64);
  v29 = *(&mut v26[0x48] as *mut u64);
  v18[4] = *(&mut v26[0x30] as *mut u64);
  v18[5] = v20;
  v18[6] = v21;
  v18[7] = v29;
  v18[8] = CONCAT71(v73,v72);
  v18[9] = CONCAT71(v75,v74);
  v18[10] = CONCAT71(v77,v76);
  v18[0xb] = CONCAT71(v79,v78);
  v9._1_7_ = v80;
  v9[0] = v16;
  v9._8_8_ = v81;
  v10._8_2_ = v83;
  v10._0_8_ = v82;
  v10[10] = v84;
  v10._11_5_ = v85;
  *(&mut v18[0xc] as *mut [u8; 16]) = v9._0_16_;
  *(&mut v18[0xe] as *mut [u8; 16]) = v10._0_16_;
  v53 += 2;
  __RNvMsF_Csd3o7nXBhynO_6threadNtB5_6Thread2id(&mut v12,a1);
  v20 = (**((a8 as i64 + 0x38) as *mut *mut *const ()))(a7,&mut v12,v11);
  v3._0_16_ = v28;
  __RNvMsF_Csd3o7nXBhynO_6threadNtB5_6Thread2id(&mut v12,a1);
  v21 = (**((a8 as i64 + 0x60) as *mut *mut *const ()))(a7,&mut v12,v11);
  __RNvMsF_Csd3o7nXBhynO_6threadNtB5_6Thread2id(&mut v12,a1);
  v24 = *((a8 as i64 + 0x40) as *mut *mut *const ());
  __RNvNtCs8IpwkmZUuEM_11thread_view11pane_layout33prose_layout_context_menu_entries(&mut v12,v3._0_16_,v20,v21,(*v24)(a7,&mut v12,v11));
  v17 = CONCAT71(v59,v58);
  if v17 <= ((v14 - v53) as u64) { // branch-flip
    v23 = v53;
    if v17 == 0 {
      /* kuna: unstructured goto to label_1025fefb8 */ panic!("kuna: unstructured goto to label_1025fefb8");
    }
  }
  else {
    __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs8IpwkmZUuEM_11thread_view(&mut v14,v53,v17,8,0x40);
  }
  v23 = v53;
  memcpy(&mut v52[v53 * 8],CONCAT71(v57,v56) as *mut (),v17 << 6);
// label_1025fefb8:
  v53 = v23 + v17;
  if CONCAT71(v55,v12) != 0 {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(CONCAT71(v57,v56) as *mut (),CONCAT71(v55,v12) << 6,8);
  }
  *a0 = v14;
  a0[1] = v52 as i64;
  a0[2] = v53;
  return;
}
