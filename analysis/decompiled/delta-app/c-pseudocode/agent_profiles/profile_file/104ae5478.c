// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: agent_profiles::profile_file::validate_length
// Address: 0x104ae5478; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RNvNtCshTRkAf01xzq_14agent_profiles12profile_file15validate_length(unsigned long *a0,void *a1,unsigned long a2,unsigned long a3,unsigned long a4,unsigned long a5)
{
  void *v1; // x0 | x20
  unsigned long *v2; // x8
  unsigned long v3; // x22
  
  if (a5 < a4) {
    if (0 <= (long)a2) { // branch-flip
      if (!a2) {
        v1 = (void *)0x1;
label_104ae5510:
        *a0 = a2;
        a0[1] = (unsigned long)v1;
        a0[2] = a2;
        a0[3] = a5;
        return;
      }
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v3 = 1;
      v1 = (void *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(a2,1);
      if (v1) {
        memcpy(v1,a1,a2);
        goto label_104ae5510;
      }
    }
    else {
      v3 = 0;
    }
    __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(v3,a2);
    a0 = v2;
  }
  *a0 = 0xffffffffffffffff;
  return;
}
