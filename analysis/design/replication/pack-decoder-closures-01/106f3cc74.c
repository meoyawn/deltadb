// Generated c pseudocode; not original source.
// Address: 0x106f3cc74; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
void __RNCINvXs7_NtCs3D23YHuNlAj_7deltadb19history_replicationNtB8_22HistoryReplicationPackNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEsf_0CselsIFnXOfRf_12delta_remote(void)
{
  unsigned long v1; // stack - 0x28
  char (*v2)[16]; // stack - 0x20 | x0
  unsigned long v3; // stack - 0x18
  
  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
  v2 = (char (*)[16])__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x28,1);
  if (v2) {
    *v2 = dat_10911b3e2;
    v2[1] = dat_10911b3f2;
    *(unsigned long *)v2[2] = dat_10911b402;
    v1 = 0x28;
    v3 = 0x28;
    __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error3msgNtNtCshxvaOLs88l5_5alloc6string6StringECselsIFnXOfRf_12delta_remote(&v1);
    return;
  }
  __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0x28); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
}
