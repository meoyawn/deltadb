// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <delta_common::comment_index::CommentIndex>::snapshot_for_buffer
// Address: 0x103b0b8b0; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RNvMs4_NtCs5yj3heXl1W2_12delta_common13comment_indexNtB5_12CommentIndex19snapshot_for_buffer(unsigned long a0,unsigned long a1,unsigned long a2,unsigned long a3,unsigned long a4)
{
  char v1 [1104]; // stack - 0x688
  long v2; // stack - 0x238 | x8
  long v3; // tmp_ldxn | x8
  unsigned long *v4; // x19
  long v5; // stack - 0x210 | x20
  unsigned long v6; // stack - 0x230
  long v7; // stack - 0x220 | x8
  long v8; // stack - 0x218 | x8
  long v9; // stack - 0x210 | x20
  
  __RNvMsF_Csd3o7nXBhynO_6threadNtB5_6Thread19transcript_snapshot(v1,a2);
  __RNvMs8_NtCsd3o7nXBhynO_6thread16transcript_indexNtB5_14ThreadSnapshot18trailing_draft_run(&v2,v1);
  __RNvMs4_NtCs5yj3heXl1W2_12delta_common13comment_indexNtB5_12CommentIndex11synchronize(a0,a1,a2,v1,&v2,a4);
  if (v2)
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v6,v2 << 7,8);
  if (v9) {
    v4 = (unsigned long *)(v8 + 0x110);
    v5 = v9;
    do {
      v3 = *(long *)*v4;
      *(long *)*v4 = v3 + -1;
      LORelease();
      if (v3 == 1) {
        DataMemoryBarrier(2,1);
        __RNvMsn_NtCshxvaOLs88l5_5alloc4syncINtB5_3ArcSNtNtCs3D23YHuNlAj_7deltadb5delta7ActorIdE9drop_slowCsd3o7nXBhynO_6thread(v4);
      }
      v4 = &v4[0x27];
      v5 -= 1;
    } while (v5);
  }
  if (v7)
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v8,v7 * 0x138,8);
  __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCsd3o7nXBhynO_6thread16transcript_index14ThreadSnapshotECs5yj3heXl1W2_12delta_common(v1);
  return;
}
