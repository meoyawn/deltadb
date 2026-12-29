// Generated c pseudocode; not original source.
// Address: 0x106f3cc10; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
void __RNCINvXs7_NtCs3D23YHuNlAj_7deltadb19history_replicationNtB8_22HistoryReplicationPackNtCscrEF41KkH36_9versioned9Versioned16decode_versionedRShEse_0CselsIFnXOfRf_12delta_remote(void)
{
  char v1 [16]; // q1 | ram 0x10911b3cd | ram 0x10911b3da
  unsigned long v2; // stack - 0x28
  char (*v3)[16]; // stack - 0x20 | x0
  unsigned long v4; // stack - 0x18
  
  __RNvCs1njKG4L9aB3_7___rustc35___rust_no_alloc_shim_is_unstable_v2();
  v3 = (char (*)[16])__RNvCs1njKG4L9aB3_7___rustc12___rust_alloc(0x25,1);
  if (v3) {
    memcpy(&v1[0xd],&dat_10911b3da,3);
    memcpy(&v1,&dat_10911b3cd,0xd);
    *v3 = dat_10911b3bd;
    v3[1] = *(unsigned __int128 *)v1;
    *(unsigned long *)&v3[1][0xd] = CONCAT53(dat_10911b3dd,dat_10911b3da);
    v2 = 0x25;
    v4 = 0x25;
    __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error3msgNtNtCshxvaOLs88l5_5alloc6string6StringECselsIFnXOfRf_12delta_remote(&v2);
    return;
  }
  __RNvNtCshxvaOLs88l5_5alloc7raw_vec12handle_error(1,0x25); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
}
