// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <agent_skills::SkillPath>::sort_key
// Address: 0x10542ee10; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RNvMCswNYa5su7Pa_12agent_skillsNtB2_9SkillPath8sort_key(unsigned long *a0,long *a1) // return-dupe x2
{
  unsigned long *v1; // stack - 0x60 | x1 | x8
  unsigned long v2; // d0 | stack - 0x78
  long v3; // stack - 0x88 | x8
  char v4; // stack - 0x41
  void *v5; // x0 | x22
  unsigned long v6; // x23
  long v7; // stack - 0x80 | x9
  unsigned long v8; // q0 | stack - 0x70
  unsigned long v9; // stack - 0x68 | x8
  void *v10; // stack - 0x58 | x21
  long v11; // stack - 0x50 | x20
  
  if (*a1 == 1) {
    __RNvMNtCsbDOmPPY3Dh7_4path8rel_pathNtB2_7RelPath7display(&v1,a1[2],a1[3],0);
    if (0 <= v11) { // branch-flip
      if (!v11) {
        *a0 = 0;
        a0[1] = 1;
        a0[2] = 0;
        if ((long)v1 <= 0)
          return;
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v10,v1,1); // return-dupe
        return;
      }
      __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
      v6 = 1;
      v5 = (void *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(v11,1);
      if (v5) {
        memcpy(v5,v10,v11);
        *a0 = v11;
        a0[1] = (unsigned long)v5;
        a0[2] = v11;
        if ((long)v1 <= 0)
          return;
        __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v10,v1,1);
        return;
      }
    }
    else {
      v6 = 0;
    }
    a1 = (long *)__RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(v6,v11);
  }
  v3 = a1[2];
  v7 = a1[3];
  v2 = 0;
  v8 = 1;
  v11 = 0x60000020;
  v1 = &v2;
  v9 = 0;
  v10 = (void *)0x1098b9fb0;
  if (!__RNvXs1b_NtCs82bWklYMk3w_3std4pathNtB6_7DisplayNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt(&v3,&v1)) {
    *a0 = v2;
    a0[1] = v8;
    a0[2] = v9;
    return;
  }
  __RNvNtCs8Mbv00yxnRz_4core6result13unwrap_failed(0x10910b9c7,0x37,&v4,0x1098b9f00,0x1098b9fe0); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
}
