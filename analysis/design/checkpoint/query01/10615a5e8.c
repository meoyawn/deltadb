// Generated c pseudocode; not original source.
// Address: 0x10615a5e8; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
void __RINvXs2N_NtCs3D23YHuNlAj_7deltadb18history_checkpointNtB7_27CheckpointReplayObjectIndexNtCscrEF41KkH36_9versioned9Versioned16encode_versionedINtNtCshxvaOLs88l5_5alloc3vec3VechEEB9_(long *a0,long *a1)
{
  long v1; // stack - 0x40 | x0
  long *v2; // x0 | x21
  long v3; // x1 | x21 | x22
  long v4; // x1
  unsigned long v5; // stack - 0x38
  
  v3 = a1[2];
  if (*a1 == v3) goto label_10615a7e4;
  while( true ) {
    *(char *)(a1[1] + v3) = 0x95;
    a1[2] = v3 + 1;
    v3 = *a0;
    v2 = (long *)__RNvYNCNKNvNtCs3D23YHuNlAj_7deltadb7storage18ACTIVE_TRANSACTION0s_0INtNtNtCs8Mbv00yxnRz_4core3ops8function6FnOnceTINtNtB19_6option6OptionQIB1O_INtNtB19_4cell4CellIB1O_INtNtNtB19_3ptr8non_null7NonNullNtB8_25StorageTransactionContextEEEEEEE9call_onceBa_(0);
    if (!*v2) break;
    if (*(unsigned long *)(v3 + 0x10) <= 0x7ffffffffffffffe) {
      *(unsigned long *)(v3 + 0x10) = *(unsigned long *)(v3 + 0x10) + 1;
      __RINvNtNtCs4XOKGQdHBC6_3rmp6encode4uint10write_uintINtNtCshxvaOLs88l5_5alloc3vec3VechEECs3D23YHuNlAj_7deltadb(&v1,a1,*(unsigned long *)(v3 + 0x20));
      if (v1 != 2) {
label_10615a788:
        __RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtNtCs4XOKGQdHBC6_3rmp6encode15ValueWriteErrorE4fromCs3D23YHuNlAj_7deltadb(v1,v5);
        *(long *)(v3 + 0x10) = *(long *)(v3 + 0x10) + -1;
        return;
      }
      *(long *)(v3 + 0x10) = *(long *)(v3 + 0x10) + -1;
      if (!*v2) break;
      v3 = a0[1];
      if (*(unsigned long *)(v3 + 0x10) <= 0x7ffffffffffffffe) {
        *(unsigned long *)(v3 + 0x10) = *(unsigned long *)(v3 + 0x10) + 1;
        __RINvNtNtCs4XOKGQdHBC6_3rmp6encode4uint10write_uintINtNtCshxvaOLs88l5_5alloc3vec3VechEECs3D23YHuNlAj_7deltadb(&v1,a1,*(unsigned long *)(v3 + 0x20));
        if (v1 != 2) goto label_10615a788;
        *(long *)(v3 + 0x10) = *(long *)(v3 + 0x10) + -1;
        if (!*v2) break;
        v3 = a0[2];
        if (*(unsigned long *)(v3 + 0x10) <= 0x7ffffffffffffffe) {
          *(unsigned long *)(v3 + 0x10) = *(unsigned long *)(v3 + 0x10) + 1;
          __RINvNtNtCs4XOKGQdHBC6_3rmp6encode4uint10write_uintINtNtCshxvaOLs88l5_5alloc3vec3VechEECs3D23YHuNlAj_7deltadb(&v1,a1,*(unsigned long *)(v3 + 0x20));
          if (v1 != 2) goto label_10615a788;
          *(long *)(v3 + 0x10) = *(long *)(v3 + 0x10) + -1;
          if (!*v2) break;
          v3 = a0[3];
          if (*(unsigned long *)(v3 + 0x10) <= 0x7ffffffffffffffe) {
            *(unsigned long *)(v3 + 0x10) = *(unsigned long *)(v3 + 0x10) + 1;
            __RINvNtNtCs4XOKGQdHBC6_3rmp6encode4uint10write_uintINtNtCshxvaOLs88l5_5alloc3vec3VechEECs3D23YHuNlAj_7deltadb(&v1,a1,*(unsigned long *)(v3 + 0x20));
            if (v1 == 2) {
              *(long *)(v3 + 0x10) = *(long *)(v3 + 0x10) + -1;
              __RINvNtCs3D23YHuNlAj_7deltadb7storage23with_active_transactionINtNtCs8Mbv00yxnRz_4core6result6ResultuNtCs6SvTSpOxgPN_6anyhow5ErrorENCINvXsu_B2_INtB2_11StorageNodeINtNtCs2EvyNBZUBuT_17delta_collections12cow_hash_map14CowHashMapNodeNtNtB4_7history5MapIdINtNtB12_6option6OptionNtNtB4_3git7BlobOidENtB2_16StorageAllocatorEENtCscrEF41KkH36_9versioned9Versioned16encode_versionedINtNtCshxvaOLs88l5_5alloc3vec3VechEE0EB4_(&a0[4],a1,0x1099474b0); // tail-call
              return;
            }
            __RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtNtCs4XOKGQdHBC6_3rmp6encode15ValueWriteErrorE4fromCs3D23YHuNlAj_7deltadb(v1,v5);
            *(long *)(v3 + 0x10) = *(long *)(v3 + 0x10) + -1;
            return;
          }
        }
      }
    }
    __RNvNtCs8Mbv00yxnRz_4core4cell30panic_already_mutably_borrowed(0x10994e178);
    v3 = v4;
label_10615a7e4:
    __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs3D23YHuNlAj_7deltadb(a1,v3,1,1,1);
    v3 = a1[2];
  }
  __RNvNtCs8Mbv00yxnRz_4core6option13expect_failed("Called outside a transactiontoo many temporary files existunexpected tagVec is sized conservativelyInvalid UTF8",0x1c,0x1099474b0); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
}
