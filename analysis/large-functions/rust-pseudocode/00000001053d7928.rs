// Kuna 1.906 unsafe Rust pseudocode, not original or necessarily buildable source.
// Binary SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// Address: 0x1053d7928
// Symbol: __RNvNtCsd3o7nXBhynO_6thread10subthreads30replace_thread_ids_in_messages
// Demangled: thread::subthreads::replace_thread_ids_in_messages

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvNtCsd3o7nXBhynO_6thread10subthreads30replace_thread_ids_in_messages(mut a0: i64, mut a1: u64, mut a2: u64)
{
  let mut v1: i64; // x0 | x8
  let mut v2: [u8; 408]; // stack - 0x2a68
  let mut v3: [u8; 8]; // stack - 0x28b8
  let mut v4: [i64; 3]; // stack - 0x28b0 | x9
  let mut v5: [u8; 16]; // q0 | stack - 0x1910 | stack - 0x28c8 | stack - 0x28d0 | x9
  let mut v6: [u8; 24]; // stack - 0x2890
  let mut v7: [u64; 33]; // stack - 0x2878 | w8
  let mut v8: [u8; 1808]; // stack - 0x2770
  let mut v9: i64; // stack - 0x2040 | x8
  let mut v10: *mut i64; // x8
  let mut v11: u64; // x9
  let mut v12: *mut u8; // stack - 0x28c0 | x19
  let mut v13: *mut u64; // x20
  let mut v14: i64; // stack - 0x28d0 | x8
  let mut v15: i64; // stack - 0x28c8 | x8
  let mut v16: *mut u8; // stack - 0x28c0 | x19 | x8
  let mut v17: *mut i64; // stack - 0x1908 | stack - 0x2898 | x8
  let mut v18: u64; // stack - 0x2060
  let mut v19: u64; // stack - 0x2038
  let mut v20: *mut u8; // stack - 0x1900 | stack - 0x28c0 | x10 | x8
  let mut v21: u32; // stack - 0x18f8
  let mut v22: u64; // stack - 0x1060
  
  v22 = 0;
  v18 = 0;
  __RNvMsE_NtCs3D23YHuNlAj_7deltadb6clientNtB5_6Buffer11as_snapshot(v2,a0,a2);
  v14 = 0;
  v15 = 8;
  v16 = core::ptr::null_mut__;
  __RNvXsk_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_5BTreeNtCs4f27QHmVCtk_11comment_set20IndexedCommentMemberNtNtB7_9allocator11RcAllocatorENtNtCs8Mbv00yxnRz_4core5clone5Clone5cloneCsd3o7nXBhynO_6thread(v3,__RNvMsF_NtNtCs3D23YHuNlAj_7deltadb6client3mapINtB5_10OrderedMapNtNtB9_13buffer_anchor12BufferAnchorNtNtCsd3o7nXBhynO_6thread15message_segment14MessageSegmentNtNtB1C_16transcript_index17TranscriptSummaryE5typedB1C_(a0 + 0x50,a2));
  if v4[0] != 0 { // branch-flip
    if v17 != core::ptr::null_mut__ {
      __RNvNtCs8Mbv00yxnRz_4core9panicking9panic_fmt(0x1090e660f,0x5b,0x1098a5d68); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
    }
    v5._0_8_ = 0;
    v17 = v4;
  }
  else {
    v5._0_8_ = 1;
    if v17 == core::ptr::null_mut__ {
      v5._0_8_ = 2;
    }
  }
  v21 = 0;
  v20 = v3;
  v5._8_8_ = v17 as u64;
  __RNvMsp_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_11BTreeCursorINtNtNtCs3D23YHuNlAj_7deltadb6client3map15OrderedMapEntryNtNtB1a_13buffer_anchor12BufferAnchorNtNtCsd3o7nXBhynO_6thread15message_segment14MessageSegmentNtNtB2D_16transcript_index17TranscriptSummaryEuNtNtB7_9allocator11RcAllocatorE13seek_to_startB2D_(v5);
  memcpy(v6,v5,0x120);
  if ((v7[0] as u32 != 0 && (v10 = *((v7 as i64 + ((v7[0] as u32) as u64 * 2 + -1) * 2 * 4) as *mut *mut i64), *v10 == 1)) && (v11 = *((v7 as i64 + (v7[0] as u32) as u64 * 4 * 4) as *mut u64), v11 < *(&mut v10[2] as *mut u32))) {
    __RNvMsp_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_11BTreeCursorINtNtNtCs3D23YHuNlAj_7deltadb6client3map15OrderedMapEntryNtNtB1a_13buffer_anchor12BufferAnchorNtNtCsd3o7nXBhynO_6thread15message_segment14MessageSegmentNtNtB2D_16transcript_index17TranscriptSummaryEuNtNtB7_9allocator11RcAllocatorE4nextB2D_(v6);
    v1 = 0xf;
    if 0xf <= (v10[v11 * 0xfe + 4] as u64) {
      v1 = v10[v11 * 0xfe + 4] - 0xf;
    }
    (*((*((v1 * 2 + 0x1090f8202) as *mut u16) as u64 * 4 + 0x1053d7c2c) as *mut *const ()))(); // jump-as-call
    return;
  }
  if v16 != core::ptr::null_mut__ { // branch-flip
    v5._8_8_ = v15;
    v5._0_8_ = v14;
    v20 = v16;
    __RNvMs4_NtCs3D23YHuNlAj_7deltadb6clientNtNtB7_15replica_context14ReplicaContext8actor_id(v8,a2);
    __RINvMsE_NtCs3D23YHuNlAj_7deltadb6clientNtB6_6Buffer13edit_as_actorNtNtCshxvaOLs88l5_5alloc6string6StringINtNtB16_3vec3VecTINtNtNtCs8Mbv00yxnRz_4core3ops5range5RangejEB12_EEECsd3o7nXBhynO_6thread(&mut v9,a0,v8,v5,a2);
    if v9 != 0 {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v19,v9 << 4,8);
    }
    __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtNtCs3D23YHuNlAj_7deltadb6client3map18OrderedMapSnapshotNtNtBI_13buffer_anchor12BufferAnchorNtNtCsd3o7nXBhynO_6thread15message_segment14MessageSegmentNtNtB2d_16transcript_index17TranscriptSummaryEEB2d_(v3);
  }
  else {
    __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtNtCs3D23YHuNlAj_7deltadb6client3map18OrderedMapSnapshotNtNtBI_13buffer_anchor12BufferAnchorNtNtCsd3o7nXBhynO_6thread15message_segment14MessageSegmentNtNtB2d_16transcript_index17TranscriptSummaryEEB2d_(v3);
    if v16 != core::ptr::null_mut__ {
      v13 = (v15 + 0x18) as *mut u64;
      v12 = v16;
      loop {
        if v13[-1] != 0 {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(*v13,v13[-1],1);
        }
        v13 = &mut v13[5];
        v12 = &mut v12[-1];
        if !(v12 != core::ptr::null_mut__) {
          break;
        }
      }
    }
    if v14 != 0 {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v15,v14 * 0x28,8);
    }
  }
  __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCs3D23YHuNlAj_7deltadb6client14BufferSnapshotECsd3o7nXBhynO_6thread(v2);
  return;
}