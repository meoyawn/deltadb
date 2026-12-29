// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: deltadb::history_replication::encode_history_replication_timeline_updates_prefix
// Address: 0x105e51f0c; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RNvNtCs3D23YHuNlAj_7deltadb19history_replication50encode_history_replication_timeline_updates_prefix(long *a0,unsigned long a1) // return-dupe
{
  long v1; // stack - 0x30 | x0
  long v2; // d0 | stack - 0x48 | x1
  long v3; // x0
  long v4; // q0 | stack - 0x40
  long v5; // stack - 0x38 | x8
  unsigned long v6; // stack - 0x28
  
  v2 = 0;
  v4 = 1;
  v5 = 0;
  if (a1 >> 0x20) {
    v3 = __RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtNtNtBN_3num5error15TryFromIntErrorE4fromCs3D23YHuNlAj_7deltadb(2);
    *a0 = -1;
    a0[1] = v3;
    return;
  }
  __RINvNtCs4XOKGQdHBC6_3rmp6encode15write_array_lenINtNtCshxvaOLs88l5_5alloc3vec3VechEECs3D23YHuNlAj_7deltadb(&v1,&v2,a1);
  if (v1 == 2) {
    *a0 = v2;
    a0[1] = v4;
    a0[2] = v5;
    return;
  }
  v3 = __RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtNtCs4XOKGQdHBC6_3rmp6encode15ValueWriteErrorE4fromCs3D23YHuNlAj_7deltadb(v1,v6);
  *a0 = -1;
  a0[1] = v3;
  if (!v2)
    return;
  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v4,v2,1);
  return;
}
