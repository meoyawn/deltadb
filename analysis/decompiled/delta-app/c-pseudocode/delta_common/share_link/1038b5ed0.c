// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <delta_common::share_link::ThreadLocation>::compact_token
// Address: 0x1038b5ed0; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RNvMNtCs5yj3heXl1W2_12delta_common10share_linkNtB2_14ThreadLocation13compact_token(unsigned long *a0,void *a1)
{
  char *v1; // x1 | x8
  long v2; // stack - 0x78 | x20
  unsigned long v3; // stack - 0x70 | x21
  unsigned long v4; // stack - 0x68 | x2
  
  __RNvMsA_Csd3o7nXBhynO_6threadNtB5_10ThreadData20transcript_buffer_id(&v2);
  if (__RNvXs2M_NtCs3D23YHuNlAj_7deltadb7historyNtB6_8BufferIdNtNtCs8Mbv00yxnRz_4core3cmp9PartialEq2eq((long)a1 + 8,&v2)) {
    v1 = NULL;
    if (*(char *)((long)a1 + 0x80) != '\xff')
      v1 = (char *)((long)a1 + 0x80);
    __RNvNtCs3D23YHuNlAj_7deltadb13buffer_anchor28encode_compact_link_location(&v2,a1,v1);
    if (v2 != -1) {
      __RINvNvNtNtCsfbAOClE9wf8_6base646engine6Engine6encode5innerNtNtB6_15general_purpose14GeneralPurposeECs5yj3heXl1W2_12delta_common(a0,(char *)0x1082688b4,v3,v4);
      if (!v2)
        return;
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v3,v2,1); // tail-call
      return;
    }
    __RNvXs4_NtCs6SvTSpOxgPN_6anyhow5errorNtB7_5ErrorNtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4drop(&v3);
  }
  *a0 = 0xffffffffffffffff;
  return;
}
