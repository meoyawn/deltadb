// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <delta_common::comment_index::CommentIndex>::snapshot_for_buffer
// Address: 0x103b0b8b0; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMs4_NtCs5yj3heXl1W2_12delta_common13comment_indexNtB5_12CommentIndex19snapshot_for_buffer(mut a0: u64, mut a1: u64, mut a2: u64, mut a3: u64, mut a4: u64)
{
  let mut v1: [u8; 1104]; // stack - 0x688
  let mut v2: i64; // stack - 0x238 | x8
  let mut v3: i64; // tmp_ldxn | x8
  let mut v4: *mut u64; // x19
  let mut v5: i64; // stack - 0x210 | x20
  let mut v6: u64; // stack - 0x230
  let mut v7: i64; // stack - 0x220 | x8
  let mut v8: i64; // stack - 0x218 | x8
  let mut v9: i64; // stack - 0x210 | x20
  
  __RNvMsF_Csd3o7nXBhynO_6threadNtB5_6Thread19transcript_snapshot(v1,a2);
  __RNvMs8_NtCsd3o7nXBhynO_6thread16transcript_indexNtB5_14ThreadSnapshot18trailing_draft_run(&mut v2,v1);
  __RNvMs4_NtCs5yj3heXl1W2_12delta_common13comment_indexNtB5_12CommentIndex11synchronize(a0,a1,a2,v1,&mut v2,a4);
  if v2 != 0 {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v6,v2 << 7,8);
  }
  if v9 != 0 {
    v4 = (v8 + 0x110) as *mut u64;
    v5 = v9;
    loop {
      v3 = *(*v4 as *mut i64);
      *(*v4 as *mut i64) = v3 + -1;
      LORelease();
      if v3 == 1 {
        DataMemoryBarrier(2,1);
        __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcSNtNtCs3D23YHuNlAj_7deltadb5delta7ActorIdE9drop_slowCsd3o7nXBhynO_6thread(v4);
      }
      v4 = &mut v4[0x27];
      v5 -= 1;
      if !(v5 != 0) {
        break;
      }
    }
  }
  if v7 != 0 {
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v8,v7 * 0x138,8);
  }
  __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsd3o7nXBhynO_6thread16transcript_index14ThreadSnapshotECs5yj3heXl1W2_12delta_common(v1);
  return;
}
