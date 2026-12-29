// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <deltadb::buffer_anchor::BufferAnchor>::decode_link_fragment
// Address: 0x1061cfcb4; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RNvMNtCs3D23YHuNlAj_7deltadb13buffer_anchorNtB2_12BufferAnchor20decode_link_fragment(struct_8 *a0,unsigned long a1,unsigned long a2) // return-dupe
{
  long v1; // stack - 0x40 | stack - 0x48 | x20 | x21
  long v2; // stack - 0x38 | stack - 0x40 | x1 | x21
  unsigned long v3; // stack - 0x38 | x1
  
  __RINvNvNtNtCsfbAOClE9wf8_6base646engine6Engine6decode5innerNtNtB6_15general_purpose14GeneralPurposeECs3D23YHuNlAj_7deltadb(&v1,(char *)0x1092172e5,a1,a2);
  if (v1 == -1) {
    v1 = v2;
    v2 = v3;
    a0->field_0x8 = __RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtNtCsfbAOClE9wf8_6base646decode11DecodeErrorE4fromCs3D23YHuNlAj_7deltadb(&v1);
    a0->field_0x0 = 0xff;
    return;
  }
  __RNvMNtCs3D23YHuNlAj_7deltadb13buffer_anchorNtB2_12BufferAnchor16decode_versioned(a0,v2,v3);
  if (!v1)
    return;
  __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v2,v1,1); // tail-call
  return;
}
