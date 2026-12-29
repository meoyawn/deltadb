// Generated c pseudocode; not original source.
// Address: 0x106d420b8; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
void __RNCINvXsv_NtCs3D23YHuNlAj_7deltadb15file_tree_stateNtB8_7InodeIdNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEs3_0Cs8hsSsqM5tuH_9delta_app(void)
{
  char v1 [16]; // q0 | ram 0x107767e8f | ram 0x107767e90
  unsigned long v2; // stack - 0x28
  unsigned long *v3; // stack - 0x20 | x0
  unsigned long v4; // stack - 0x18
  
  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
  v3 = (unsigned long *)__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x1f,1);
  if (v3) {
    *v3 = dat_107767e80;
    v3[1] = CONCAT17(dat_107767e8f,dat_107767e88);
    memcpy(&v1[1],&dat_107767e90,0xf);
    v1[0] = dat_107767e8f;
    *(char (*)[16])((long)v3 + 0xf) = *(unsigned __int128 *)v1;
    v2 = 0x1f;
    v4 = 0x1f;
    __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error3msgNtNtCshxvaOLs88l5_5alloc6string6StringECs8hsSsqM5tuH_9delta_app(&v2);
    return;
  }
  __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0x1f); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
}
