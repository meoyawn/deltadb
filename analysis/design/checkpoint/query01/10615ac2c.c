// Generated c pseudocode; not original source.
// Address: 0x10615ac2c; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
void __RINvXs2U_NtCs3D23YHuNlAj_7deltadb18history_checkpointNtB7_23CheckpointReplayHistoryNtCscrEF41KkH36_9versioned9Versioned16encode_versionedINtNtCshxvaOLs88l5_5alloc3vec3VechEEB9_(void *a0,long *a1)
{
  long v1; // stack - 0x40 | x0
  long v2; // x1 | x21
  long v3; // x1
  unsigned long v4; // stack - 0x38
  
  v2 = a1[2];
  if (*a1 == v2) {
    __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs3D23YHuNlAj_7deltadb(a1,v2,1,1,1);
    v2 = a1[2];
  }
  *(char *)(a1[1] + v2) = 0x98;
  a1[2] = v2 + 1;
  if (__RINvXs1m_NtNtCs3D23YHuNlAj_7deltadb7history3dagNtB7_10HistoryDagNtCscrEF41KkH36_9versioned9Versioned16encode_versionedINtNtCshxvaOLs88l5_5alloc3vec3VechEEBb_((long)a0 + 0x18,a1))
    return;
  v2 = ((long *)a0)[0x46];
  if (!*(long *)__RNvYNCNKNvNtCs3D23YHuNlAj_7deltadb7storage18ACTIVE_TRANSACTION0s_0INtNtNtCs8Mbv00yxnRz_4core3ops8function6FnOnceTINtNtB19_6option6OptionQIB1O_INtNtB19_4cell4CellIB1O_INtNtNtB19_3ptr8non_null7NonNullNtB8_25StorageTransactionContextEEEEEEE9call_onceBa_())
    __RNvNtCs8Mbv00yxnRz_4core6option13expect_failed("Called outside a transactiontoo many temporary files existunexpected tagVec is sized conservativelyInvalid UTF8",0x1c,0x1099474b0); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
  if (0x7fffffffffffffff <= *(unsigned long *)(v2 + 0x10)) { // branch-flip
    __RNvNtCs8Mbv00yxnRz_4core4cell30panic_already_mutably_borrowed(0x10994e178);
    v2 = v3;
  }
  else {
    *(unsigned long *)(v2 + 0x10) = *(unsigned long *)(v2 + 0x10) + 1;
    __RINvNtNtCs4XOKGQdHBC6_3rmp6encode4uint10write_uintINtNtCshxvaOLs88l5_5alloc3vec3VechEECs3D23YHuNlAj_7deltadb(&v1,a1,*(unsigned long *)(v2 + 0x20));
    if (v1 != 2) {
      __RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtNtCs4XOKGQdHBC6_3rmp6encode15ValueWriteErrorE4fromCs3D23YHuNlAj_7deltadb(v1,v4);
      *(long *)(v2 + 0x10) = *(long *)(v2 + 0x10) + -1;
      return;
    }
    *(long *)(v2 + 0x10) = *(long *)(v2 + 0x10) + -1;
    v2 = a1[2];
    if (*a1 != v2) goto label_10615acf0;
  }
  __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs3D23YHuNlAj_7deltadb(a1,v2,1,1,1);
  v2 = a1[2];
label_10615acf0:
  *(char *)(a1[1] + v2) = 0xc0;
  v2 += 1;
  a1[2] = v2;
  if (((char *)a0)[0x110] != '\x02') { // branch-flip
    if (*a1 == v2) {
      __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs3D23YHuNlAj_7deltadb(a1,v2,1,1,1);
      v2 = a1[2];
    }
    *(char *)(a1[1] + v2) = 0x91;
    a1[2] = v2 + 1;
    if (__RINvXs2W_NtCs3D23YHuNlAj_7deltadb18history_checkpointNtB7_24CheckpointReplayProgressNtCscrEF41KkH36_9versioned9Versioned16encode_versionedINtNtCshxvaOLs88l5_5alloc3vec3VechEEB9_((long)a0 + 0x108,a1))
      return;
  }
  else {
    if (*a1 == v2) {
      __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs3D23YHuNlAj_7deltadb(a1,v2,1,1,1);
      v2 = a1[2];
    }
    *(char *)(a1[1] + v2) = 0x90;
    a1[2] = v2 + 1;
  }
  if (((char *)a0)[0x1e0] != '\x02') { // branch-flip
    v2 = a1[2];
    if (*a1 == v2) {
      __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs3D23YHuNlAj_7deltadb(a1,v2,1,1,1);
      v2 = a1[2];
    }
    *(char *)(a1[1] + v2) = 0x91;
    a1[2] = v2 + 1;
    if (__RINvXsR_NtCs3D23YHuNlAj_7deltadb18history_checkpointNtB6_20CachedCheckpointBaseNtCscrEF41KkH36_9versioned9Versioned16encode_versionedINtNtCshxvaOLs88l5_5alloc3vec3VechEEB8_((long)a0 + 0x1d8,a1))
      return;
  }
  else {
    v2 = a1[2];
    if (*a1 == v2) {
      __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs3D23YHuNlAj_7deltadb(a1,v2,1,1,1);
      v2 = a1[2];
    }
    *(char *)(a1[1] + v2) = 0x90;
    a1[2] = v2 + 1;
  }
  if ((!__RINvXs2N_NtCs3D23YHuNlAj_7deltadb18history_checkpointNtB7_27CheckpointReplayObjectIndexNtCscrEF41KkH36_9versioned9Versioned16encode_versionedINtNtCshxvaOLs88l5_5alloc3vec3VechEEB9_((long)a0 + 0x238,a1)) && (!__RINvNtCs3D23YHuNlAj_7deltadb7storage23with_active_transactionINtNtCs8Mbv00yxnRz_4core6result6ResultuNtCs6SvTSpOxgPN_6anyhow5ErrorENCINvXsu_B2_INtB2_11StorageNodeINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map14CowHashMapNodeNtNtB4_7history5MapIdINtNtB12_6option6OptionNtNtB4_3git7BlobOidENtB2_16StorageAllocatorEENtCscrEF41KkH36_9versioned9Versioned16encode_versionedINtNtCshxvaOLs88l5_5alloc3vec3VechEE0EB4_((long)a0 + 0x260,a1,0x1099474b0))) {
    __RINvXsp_CscrEF41KkH36_9versionedINtNtCshxvaOLs88l5_5alloc3vec3VecTNtNtCs3D23YHuNlAj_7deltadb7history12DeltaBatchIdNtB14_14HistoryVersionEENtB6_9Versioned16encode_versionedIBv_hEEB16_(a0,a1); // tail-call
    return;
  }
  return;
}
