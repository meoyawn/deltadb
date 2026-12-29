// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: delta_app::eval_run::base_data_directory
// Address: 0x1005c6dc0; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RNvNtCs8hsSsqM5tuH_9delta_app8eval_run19base_data_directory(long *a0,void *a1)
{
  long v1; // d0 | stack - 0x38 | stack - 0x50 | x9
  long v2; // stack - 0x38 | x1 | x9
  unsigned long v3; // x0
  long v4; // q0 | stack - 0x30 | stack - 0x48 | x8
  long v5; // stack - 0x28 | stack - 0x40 | x10 | x8
  long v6; // stack - 0x30 | x20 | x8
  long v7; // stack - 0x28 | x1 | x10
  
  if (((long *)a1)[3] != -1) {
    __RNvNtCs8hsSsqM5tuH_9delta_app8eval_run13absolute_path(&v2,((unsigned long *)a1)[4],((unsigned long *)a1)[5]);
    if (v2 == -1) {
      *a0 = -1;
      a0[1] = v6;
      return;
    }
    v1 = v2;
    v4 = v6;
    v5 = v7;
    goto label_1005c6e80;
  }
  if (((unsigned char *)a1)[0x48] & 1) { // branch-flip
    v3 = 0;
label_1005c6e58:
    __RNvNtCsf6Ugp14WWaS_9delta_app5paths22channel_data_directory(&v2,v3);
    __RNvMs16_NtCs82bWklYMk3w_3std4pathNtB6_4Path11to_path_buf(&v1,v6,v7);
  }
  else {
    if (((unsigned char *)a1)[0x49] & 1) {
      v3 = 1;
      goto label_1005c6e58;
    }
    if (((unsigned char *)a1)[0x4a] & 1) {
      v3 = 2;
      goto label_1005c6e58;
    }
    __RNvNtCsf6Ugp14WWaS_9delta_app5paths14data_directory(&v2);
    __RNvMs16_NtCs82bWklYMk3w_3std4pathNtB6_4Path11to_path_buf(&v1,v6,v7);
  }
  if (v2)
    __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v6,v2,1);
label_1005c6e80:
  *a0 = v1;
  a0[1] = v4;
  a0[2] = v5;
  return;
}
