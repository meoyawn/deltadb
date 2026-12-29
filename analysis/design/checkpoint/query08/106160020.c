// Generated c pseudocode; not original source.
// Address: 0x106160020; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
void __RINvXs2s_NtCs3D23YHuNlAj_7deltadb18history_checkpointNtB7_22CheckpointWorktreeFileNtCscrEF41KkH36_9versioned9Versioned16encode_versionedINtNtCshxvaOLs88l5_5alloc3vec3VechEEB9_(void *a0,long *a1)
{
  unsigned char v1; // w8
  long v2; // stack - 0x30 | x0
  long v3; // x0 | x1
  unsigned long v4; // x1
  unsigned long v5; // stack - 0x28
  
  v3 = a1[2];
  if (*a1 == v3) {
    __RINvNvMs2_NtCshxvaOLs88l5_5alloc7raw_vecINtB8_11RawVecInnerpE7reserve21do_reserve_and_handleNtNtBa_5alloc6GlobalECs3D23YHuNlAj_7deltadb(a1,v3,1,1,1);
    v3 = a1[2];
  }
  *(char *)(a1[1] + v3) = 0x94;
  a1[2] = v3 + 1;
  if (__RINvXs13_NtNtCs3D23YHuNlAj_7deltadb10repository3dagNtB7_21RepositoryFileVersionNtCscrEF41KkH36_9versioned9Versioned16encode_versionedINtNtCshxvaOLs88l5_5alloc3vec3VechEEBb_(a0,a1))
    return;
  if (__RINvXsB_NtCs3D23YHuNlAj_7deltadb9file_treeINtB6_12ModeRegisterNtNtB8_5delta7DeltaIdENtCscrEF41KkH36_9versioned9Versioned16encode_versionedINtNtCshxvaOLs88l5_5alloc3vec3VechEEB8_((long)a0 + 0x58,a1))
    return;
  v1 = ((unsigned char *)a0)[0x80];
  if (3 <= v1) { // branch-flip
    if (5 <= v1) { // branch-flip
      if (v1 != 5) {
        __RINvNtCs4XOKGQdHBC6_3rmp6encode15write_array_lenINtNtCshxvaOLs88l5_5alloc3vec3VechEECs3D23YHuNlAj_7deltadb(&v2,a1,2);
        if (v2 != 2) {
          __RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtNtCs4XOKGQdHBC6_3rmp6encode15ValueWriteErrorE4fromCs3D23YHuNlAj_7deltadb(v2,v5); // return-dupe, tail-call
          return;
        }
        v4 = 6;
        goto label_106160324;
      }
      __RINvNtCs4XOKGQdHBC6_3rmp6encode15write_array_lenINtNtCshxvaOLs88l5_5alloc3vec3VechEECs3D23YHuNlAj_7deltadb(&v2,a1,2);
      if (((v2 != 2) || (__RINvNtNtCs4XOKGQdHBC6_3rmp6encode4uint10write_uintINtNtCshxvaOLs88l5_5alloc3vec3VechEECs3D23YHuNlAj_7deltadb(&v2,a1,5), v2 != 2)) || (__RINvNtCs4XOKGQdHBC6_3rmp6encode15write_array_lenINtNtCshxvaOLs88l5_5alloc3vec3VechEECs3D23YHuNlAj_7deltadb(&v2,a1,2), v2 != 2)) {
        __RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtNtCs4XOKGQdHBC6_3rmp6encode15ValueWriteErrorE4fromCs3D23YHuNlAj_7deltadb(v2,v5);
        return;
      }
      if (__RINvXsn_CscrEF41KkH36_9versionedAhj14_NtB6_9Versioned16encode_versionedINtNtCshxvaOLs88l5_5alloc3vec3VechEECs3D23YHuNlAj_7deltadb((long)a0 + 0x81,a1))
        return;
      v3 = (long)a0 + 0x98;
label_1061602a0:
      v3 = __RINvXsl_NtCs3D23YHuNlAj_7deltadb13worktree_textINtB6_16WorktreeTextFileNtNtB8_7storage16StorageAllocatorENtCscrEF41KkH36_9versioned9Versioned16encode_versionedINtNtCshxvaOLs88l5_5alloc3vec3VechEEB8_(v3,a1);
    }
    else if (v1 != 3) { // branch-flip
      __RINvNtCs4XOKGQdHBC6_3rmp6encode15write_array_lenINtNtCshxvaOLs88l5_5alloc3vec3VechEECs3D23YHuNlAj_7deltadb(&v2,a1,2);
      if ((v2 != 2) || (__RINvNtNtCs4XOKGQdHBC6_3rmp6encode4uint10write_uintINtNtCshxvaOLs88l5_5alloc3vec3VechEECs3D23YHuNlAj_7deltadb(&v2,a1,4), v2 != 2)) {
        __RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtNtCs4XOKGQdHBC6_3rmp6encode15ValueWriteErrorE4fromCs3D23YHuNlAj_7deltadb(v2,v5);
        return;
      }
      v3 = __RINvXst_CscrEF41KkH36_9versionedNtNtCs4z3ic4TTpvl_5bytes5bytes5BytesNtB6_9Versioned16encode_versionedINtNtCshxvaOLs88l5_5alloc3vec3VechEECs3D23YHuNlAj_7deltadb((long)a0 + 0x88,a1);
    }
    else {
      __RINvNtCs4XOKGQdHBC6_3rmp6encode15write_array_lenINtNtCshxvaOLs88l5_5alloc3vec3VechEECs3D23YHuNlAj_7deltadb(&v2,a1,2);
      if (v2 != 2) {
        __RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtNtCs4XOKGQdHBC6_3rmp6encode15ValueWriteErrorE4fromCs3D23YHuNlAj_7deltadb(v2,v5);
        return;
      }
      v4 = 3;
label_106160324:
      __RINvNtNtCs4XOKGQdHBC6_3rmp6encode4uint10write_uintINtNtCshxvaOLs88l5_5alloc3vec3VechEECs3D23YHuNlAj_7deltadb(&v2,a1,v4);
      if ((v2 != 2) || (__RINvNtCs4XOKGQdHBC6_3rmp6encode15write_array_lenINtNtCshxvaOLs88l5_5alloc3vec3VechEECs3D23YHuNlAj_7deltadb(&v2,a1,1), v2 != 2)) {
        __RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtNtCs4XOKGQdHBC6_3rmp6encode15ValueWriteErrorE4fromCs3D23YHuNlAj_7deltadb(v2,v5);
        return;
      }
      v3 = __RINvXsn_CscrEF41KkH36_9versionedAhj14_NtB6_9Versioned16encode_versionedINtNtCshxvaOLs88l5_5alloc3vec3VechEECs3D23YHuNlAj_7deltadb((long)a0 + 0x81,a1);
    }
  }
  else {
    if (!v1) {
      __RINvNtCs4XOKGQdHBC6_3rmp6encode15write_array_lenINtNtCshxvaOLs88l5_5alloc3vec3VechEECs3D23YHuNlAj_7deltadb(&v2,a1,2);
      if (((v2 != 2) || (__RINvNtNtCs4XOKGQdHBC6_3rmp6encode4uint10write_uintINtNtCshxvaOLs88l5_5alloc3vec3VechEECs3D23YHuNlAj_7deltadb(&v2,a1,0), v2 != 2)) || (__RINvNtCs4XOKGQdHBC6_3rmp6encode15write_array_lenINtNtCshxvaOLs88l5_5alloc3vec3VechEECs3D23YHuNlAj_7deltadb(&v2,a1,3), v2 != 2)) {
        __RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtNtCs4XOKGQdHBC6_3rmp6encode15ValueWriteErrorE4fromCs3D23YHuNlAj_7deltadb(v2,v5);
        return;
      }
      if (__RINvXs1i_NtCs3D23YHuNlAj_7deltadb5deltaNtB7_7DeltaIdNtCscrEF41KkH36_9versioned9Versioned16encode_versionedINtNtCshxvaOLs88l5_5alloc3vec3VechEEB9_((long)a0 + 0x1b0,a1))
        return;
      if (__RINvXso_CscrEF41KkH36_9versionedINtNtCs8Mbv00yxnRz_4core6option6OptionNtNtCs3D23YHuNlAj_7deltadb3git7BlobOidENtB6_9Versioned16encode_versionedINtNtCshxvaOLs88l5_5alloc3vec3VechEEB1a_((long)a0 + 0x81,a1))
        return;
      if (__RINvXso_CscrEF41KkH36_9versionedINtNtCs8Mbv00yxnRz_4core6option6OptionINtNtCs3D23YHuNlAj_7deltadb14fragment_index13FragmentIndexNtNtB1b_5delta7DeltaIdNtNtB1b_7storage16StorageAllocatorEENtB6_9Versioned16encode_versionedINtNtCshxvaOLs88l5_5alloc3vec3VechEEB1b_((long)a0 + 0x98,a1))
        return;
      __RINvXs17_NtCs3D23YHuNlAj_7deltadb9file_treeINtB7_18LineEndingRegisterNtNtB9_5delta7DeltaIdENtCscrEF41KkH36_9versioned9Versioned16encode_versionedINtNtCshxvaOLs88l5_5alloc3vec3VechEEB9_((long)a0 + 0x30,a1); // return-dupe, tail-call
      return;
    }
    if (v1 != 1) {
      __RINvNtCs4XOKGQdHBC6_3rmp6encode15write_array_lenINtNtCshxvaOLs88l5_5alloc3vec3VechEECs3D23YHuNlAj_7deltadb(&v2,a1,2);
      if ((v2 != 2) || (__RINvNtNtCs4XOKGQdHBC6_3rmp6encode4uint10write_uintINtNtCshxvaOLs88l5_5alloc3vec3VechEECs3D23YHuNlAj_7deltadb(&v2,a1,2), v2 != 2)) {
        __RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtNtCs4XOKGQdHBC6_3rmp6encode15ValueWriteErrorE4fromCs3D23YHuNlAj_7deltadb(v2,v5);
        return;
      }
      v3 = (long)a0 + 0x88;
      goto label_1061602a0;
    }
    __RINvNtCs4XOKGQdHBC6_3rmp6encode15write_array_lenINtNtCshxvaOLs88l5_5alloc3vec3VechEECs3D23YHuNlAj_7deltadb(&v2,a1,2);
    if (((v2 != 2) || (__RINvNtNtCs4XOKGQdHBC6_3rmp6encode4uint10write_uintINtNtCshxvaOLs88l5_5alloc3vec3VechEECs3D23YHuNlAj_7deltadb(&v2,a1,1), v2 != 2)) || (__RINvNtCs4XOKGQdHBC6_3rmp6encode15write_array_lenINtNtCshxvaOLs88l5_5alloc3vec3VechEECs3D23YHuNlAj_7deltadb(&v2,a1,3), v2 != 2)) {
      __RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtNtCs4XOKGQdHBC6_3rmp6encode15ValueWriteErrorE4fromCs3D23YHuNlAj_7deltadb(v2,v5);
      return;
    }
    if (__RINvXsn_CscrEF41KkH36_9versionedAhj14_NtB6_9Versioned16encode_versionedINtNtCshxvaOLs88l5_5alloc3vec3VechEECs3D23YHuNlAj_7deltadb((long)a0 + 0x81,a1))
      return;
    if (__RINvXsM_NtCs3D23YHuNlAj_7deltadb14fragment_indexINtB6_13FragmentIndexNtNtB8_5delta7DeltaIdNtNtB8_7storage16StorageAllocatorENtCscrEF41KkH36_9versioned9Versioned16encode_versionedINtNtCshxvaOLs88l5_5alloc3vec3VechEEB8_((long)a0 + 0x98,a1))
      return;
    v3 = __RINvXs1i_NtCs3D23YHuNlAj_7deltadb5deltaNtB7_7DeltaIdNtCscrEF41KkH36_9versioned9Versioned16encode_versionedINtNtCshxvaOLs88l5_5alloc3vec3VechEEB9_((long)a0 + 0x1b0,a1);
  }
  if (v3)
    return;
  __RINvXs17_NtCs3D23YHuNlAj_7deltadb9file_treeINtB7_18LineEndingRegisterNtNtB9_5delta7DeltaIdENtCscrEF41KkH36_9versioned9Versioned16encode_versionedINtNtCshxvaOLs88l5_5alloc3vec3VechEEB9_((long)a0 + 0x30,a1);
  return;
}
