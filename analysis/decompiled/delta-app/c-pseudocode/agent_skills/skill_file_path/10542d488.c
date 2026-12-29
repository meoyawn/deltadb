// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: agent_skills::skill_file_path
// Address: 0x10542d488; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RNvCswNYa5su7Pa_12agent_skills15skill_file_path(unsigned long *a0,void *a1)
{
  long v1; // stack - 0x58 | x1
  void *v2; // x0 | x21
  unsigned long v3; // x10 | x9
  unsigned long v4; // x22
  void *v5; // stack - 0x50 | x20
  long v6; // stack - 0x48 | x19
  
  v3 = ((unsigned long *)a1)[0x11] ^ 0x8000000000000000;
  if (0 <= (long)((unsigned long *)a1)[0x11])
    v3 = 2;
  if (v3 != 1) {
    if (v3 != 2)
      __RNvNtCs8Mbv00yxnRz_4core9panicking9panic_fmt(0x1090fb991,0xbf,0x1098b9c68); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
    __RNvMNtCsbDOmPPY3Dh7_4path8rel_pathNtB2_7RelPath7display(&v1,((unsigned long *)a1)[0x12],((unsigned long *)a1)[0x13],0);
    if (0 <= v6) { // branch-flip
      if (!v6) {
        *a0 = 0;
        a0[1] = 1;
        a0[2] = 0;
label_10542d588:
        if (1 <= v1) {
          __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v5,v1,1); // tail-call
          return;
        }
        return;
      }
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v4 = 1;
      v2 = (void *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v6,1);
      if (v2) {
        memcpy(v2,v5,v6);
        *a0 = v6;
        a0[1] = (unsigned long)v2;
        a0[2] = v6;
        goto label_10542d588;
      }
    }
    else {
      v4 = 0;
    }
    a1 = (void *)__RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(v4,v6);
  }
  __RNvXs4_NtCshxvaOLs88l5_5alloc6stringNtB5_6StringNtNtCs8Mbv00yxnRz_4core5clone5Clone5clone((long)a1 + 0x90); // tail-call
  return;
}
