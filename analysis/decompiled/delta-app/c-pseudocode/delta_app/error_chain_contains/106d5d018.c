// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: delta_app::error_chain_contains::<deltadb::client::LocalTimelineResetUnavailableError>
// Address: 0x106d5d018; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

unsigned long __RINvCs8hsSsqM5tuH_9delta_app20error_chain_containsNtNtCs3D23YHuNlAj_7deltadb6client34LocalTimelineResetUnavailableErrorEB2_(void)
{
  long v1 [2]; // stack - 0x70 | x0
  long v2; // stack - 0x50 | x8
  long *v3; // x0 | x19
  long v4; // x1 | x8
  unsigned long v5; // x19
  void *v6; // pc | x24
  unsigned __int128 v7; // x1:x0
  long v8; // stack - 0x60 | x8
  long v9; // stack - 0x48 | x9
  
  __RNvMNtCs6SvTSpOxgPN_6anyhow5errorNtB4_5Error5chain(v1);
  v7 = __RNvXs_NtCs6SvTSpOxgPN_6anyhow5chainNtB6_5ChainNtNtNtNtCs8Mbv00yxnRz_4core4iter6traits8iterator8Iterator4next(v1);
  v4 = SUB168(v7,8);
  v3 = SUB168(v7,0);
  while( true ) {
    v5 = 0;
    if (!v3) {
label_106d5d0f8:
      if ((v1[0]) && (v8))
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v1[0],v8 << 4,8);
      return v5;
    }
    v6 = *(void **)(v4 + 0x38);
    (*v6)(&v2,v3);
    if ((v9 == 0x64d53280e4f5671 && v2 == -0x64ed2b48cd26c2d6) || ((((*v6)(&v2,v3), v9 == 0x72e2e2867149babd && v2 == -0x2a7d1dafa962703f && (*(char *)&v3[1] == '\t')) && (v4 = *v3, __RINvCs8hsSsqM5tuH_9delta_app20error_chain_containsNtNtCs3D23YHuNlAj_7deltadb6client34LocalTimelineResetUnavailableErrorEB2_(v4 + 0x10) & 1)))) {
      v5 = 1;
      goto label_106d5d0f8;
    }
    v7 = __RNvXs_NtCs6SvTSpOxgPN_6anyhow5chainNtB6_5ChainNtNtNtNtCs8Mbv00yxnRz_4core4iter6traits8iterator8Iterator4next(v1);
    v4 = SUB168(v7,8);
    v3 = SUB168(v7,0);
  }
}
