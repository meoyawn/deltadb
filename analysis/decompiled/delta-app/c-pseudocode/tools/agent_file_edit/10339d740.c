// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: tools::agent_file_edit::diff::compact_range
// Address: 0x10339d740; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RNvNtNtCsjRfj4QlNGuc_5tools15agent_file_edit4diff13compact_range(unsigned long *a0,int a1,long a2)
{
  long v1; // stack - 0x70 | x1
  int *v2; // stack - 0x60 | x9
  int v3; // stack - 0x64 | w0 | w9
  void *v4; // x0 | x20
  long v5; // x1 | x19
  unsigned long v6; // x22
  unsigned __int128 v7; // x1:x0
  void *v8; // stack - 0x58
  char *v9; // sp | stack - 0x50 | x9
  void *v10; // stack - 0x48
  
  v3 = a1;
  if (a2)
    v3 = a1 + 1;
  v1 = a2;
  if (a2 == 1) {
    v7 = __RNvMsa_NtNtNtCs8Mbv00yxnRz_4core3fmt3num3impm4__fmt(a1 + 1,&v2,10);
    v5 = SUB168(v7,8);
    if (0 <= v5) { // branch-flip
      if (!v5) {
        v4 = (void *)0x1;
label_10339d81c:
        *a0 = v5;
        a0[1] = (unsigned long)v4;
        a0[2] = v5;
        return;
      }
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v6 = 1;
      v4 = (void *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v5,1);
      if (v4) {
        memcpy(v4,SUB168(v7,0),v5);
        goto label_10339d81c;
      }
    }
    else {
      v6 = 0;
    }
    __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(v6,v5);
  }
  v2 = &v3;
  v8 = __RNvXs8_NtNtNtCs8Mbv00yxnRz_4core3fmt3num3impmNtB9_7Display3fmt;
  v10 = __RNvXsd_NtNtNtCs8Mbv00yxnRz_4core3fmt3num3impyNtB9_7Display3fmt;
  v9 = &v1;
  __RNvNvNtCshxvaOLs88l5_5alloc3fmt6format12format_inner(0x1093ab851,&v2);
  return;
}
