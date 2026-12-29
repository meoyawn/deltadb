// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: delta_app::git_fetch::preferred_fetch_should_skip_default_fetch
// Address: 0x106d96864; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

unsigned long __RNvNtCsf6Ugp14WWaS_9delta_app9git_fetch41preferred_fetch_should_skip_default_fetch(void)
{
  long v1 [2]; // stack - 0x60 | x0
  long v2; // stack - 0x40 | x8
  unsigned long v3; // x0 | x19
  unsigned __int128 v4; // x1:x0
  long v5; // stack - 0x50 | x8
  long v6; // stack - 0x38 | x9
  
  __RNvMNtCs6SvTSpOxgPN_6anyhow5errorNtB4_5Error5chain(v1);
  do {
    v4 = __RNvXs_NtCs6SvTSpOxgPN_6anyhow5chainNtB6_5ChainNtNtNtNtCs8Mbv00yxnRz_4core4iter6traits8iterator8Iterator4next(v1);
    v3 = SUB168(v4,0);
    if (!v3) goto label_106d968dc;
    (**(void **)(SUB168(v4,8) + 0x38))(&v2,v3);
  } while (v6 != 0x7fd0684534b57b4d || v2 != -0x2d566b1573606387);
  v3 = *(unsigned char *)(v3 + 0x20) <= 3;
label_106d968dc:
  if ((v1[0]) && (v5))
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v1[0],v5 << 4,8);
  return v3;
}
