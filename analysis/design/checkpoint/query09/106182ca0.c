// Generated c pseudocode; not original source.
// Address: 0x106182ca0; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
void __RNvMs6_NtCs3D23YHuNlAj_7deltadb18history_checkpointNtB5_23CheckpointScratchBuffer25install_checkpoint_object(unsigned short *a0,char *a1,long *a2,void *a3) // return-dupe x2
{
  char v1; // w23
  unsigned long v2; // x21
  char v3 [16]; // q1 | stack - 0x17f8 | stack - 0x17fc | stack - 0x1800 | stack - 0x1860
  long v4; // stack - 0x1810 | x26
  undefined8 v5; // stack - 0x1808 | x20
  unsigned long v6; // stack - 0x17f8 | x22
  char v7 [16]; // q0 | stack - 0x1810
  undefined8 v8; // stack - 0x1808 | x23
  char v9 [16]; // d0 | q0 | ram 0x106fe71f0 | stack - 0x1808 | stack - 0x1810 | stack - 0x1ae8 | stack - 0x1af0 | w8 | x0 | x10 | x20 | x23 | x26 | x8 | x9
  char v10 [40]; // stack - 0x17e8
  char v11 [40]; // stack - 0x17c0
  char v12 [40]; // stack - 0x1798
  char v13 [16]; // q0 | stack - 0x1810 | stack - 0x1840 | stack - 0x1ae0
  char v14 [40]; // stack - 0x1770
  char v15 [1576]; // stack - 0x1720
  char v16 [16]; // q0 | stack - 0x1810 | stack - 0x1870
  long v17; // d0 | stack - 0x1ad0
  int v18; // stack - 0x1800 | w13
  char v19 [264]; // stack - 0x1978
  char v20 [40]; // stack - 0x1aa8
  char v21 [40]; // stack - 0x1a80
  char v22 [40]; // stack - 0x1a58
  char v23 [40]; // stack - 0x1a30
  char v24 [48]; // stack - 0x19e0
  char v25 [24]; // stack - 0x1ac0
  undefined8 v26; // d0 | q0 | stack - 0x1810 | stack - 0x1af0 | x0 | x24 | x8
  long v27; // d0 | stack - 0x1810 | stack - 0x1ad0 | stack - 0x1af0 | x8
  unsigned long v28; // q0 | stack - 0x1808 | stack - 0x1ac8 | stack - 0x1ae8
  char v29 [16]; // d1 | q0 | q1 | stack - 0x1810 | stack - 0x1840 | stack - 0x1ae0
  unsigned long v30; // q0 | stack - 0x1ac8
  unsigned long v31; // d0 | stack - 0x1810 | stack - 0x1a08
  unsigned long v32; // q0 | stack - 0x1808 | stack - 0x1a00
  unsigned long v33; // stack - 0x17f0 | stack - 0x19e8 | x8
  unsigned long v34; // d0 | stack - 0x1830 | stack - 0x19b0
  unsigned long v35; // q0 | stack - 0x1828 | stack - 0x19a8
  unsigned long v36; // stack - 0x1820 | stack - 0x19a0 | x8
  char v37 [16]; // q0 | stack - 0x17f8 | stack - 0x17fc | stack - 0x1800 | stack - 0x1988 | stack - 0x1990 | stack - 0x19a8 | stack - 0x19b0
  unsigned long v38; // stack - 0x17f0 | stack - 0x1980 | stack - 0x19a0 | x8
  unsigned long v39; // stack - 0x17f0 | stack - 0x1850 | x8
  unsigned long v40; // d0 | stack - 0x1830
  unsigned long v41; // q0 | stack - 0x1828
  unsigned long v42; // stack - 0x1820 | x8
  unsigned int v43; // stack - 0x17fc
  unsigned long v44; // q0 | stack - 0x17f8 | stack - 0x1988 | x22
  unsigned long v45; // stack - 0x17f0 | x8
  char v46 [16]; // q0 | stack - 0x1748 | stack - 0x1840
  unsigned long v47; // stack - 0x1728 | stack - 0x1820 | x8
  unsigned int v48; // stack - 0x10f8
  unsigned long v49; // stack - 0x1060
  
  v49 = 0;
  v1 = *a1;
  if (((v1) && (v1 == '\x01')) || ((*(long *)&a1[2] != *a2 || *(long *)&a1[10] != a2[1]) || *(int *)&a1[0x12] != *(int *)&a2[2])) {
    *a0 = 0;
    return;
  }
  __RNvMsw_NtCs3D23YHuNlAj_7deltadb3gitNtB5_7BlobOid12digest_bytes(v9,((unsigned long *)a3)[1],((unsigned long *)a3)[2]);
  if ((*(unsigned long *)v9 != *a2 || *(unsigned long *)&v9[8] != a2[1]) || v18 != *(int *)&a2[2]) {
    *(unsigned long *)&v9[8] = (unsigned long)__RNvXsq_NtCs3D23YHuNlAj_7deltadb3gitNtB5_9CommitOidNtNtCs8Mbv00yxnRz_4core3fmt7Display3fmt;
    *(unsigned long *)v9 = (unsigned long)a2;
    *(unsigned long *)&a0[4] = __RNvNtCs6SvTSpOxgPN_6anyhow9___private10format_err(0x10943a26b,v9);
label_106182d08:
    *(char *)a0 = 1;
    return;
  }
  if (v1 == '\x01') {
    __RNvNtCs8Mbv00yxnRz_4core9panicking9panic_fmt("internal error: entered unreachable code: non-matching variants returned abovea text checkpoint inode skeleton has a fragment indexmapinternal error: entered unreachable code: expected a leaf nodeaccepted insertion ranges must lie on UTF-8 boundariesfailed to fill whole bufferTryFromIntErrorCowBTreeMapSummarylen",0x9d,0x109947a08);
    __RNvNtCs8Mbv00yxnRz_4core9panicking9panic_fmt("internal error: entered unreachable code: non-matching variants returned abovea text checkpoint inode skeleton has a fragment indexmapinternal error: entered unreachable code: expected a leaf nodeaccepted insertion ranges must lie on UTF-8 boundariesfailed to fill whole bufferTryFromIntErrorCowBTreeMapSummarylen",0x9d,0x109947a20); // return-dupe, warn: funcboundflow: fall-through reached the next function entry; truncating flow here
  }
  if (a1[1] & 1U) { // branch-flip
    __RNvMs0_NtCs3D23YHuNlAj_7deltadb18history_checkpointNtB5_36HistoryCheckpointScratchBufferObject10text_bytes(v9,a3);
    v4 = *(unsigned long *)v9;
    v5 = *(unsigned long *)&v9[8];
    v6 = v44;
  }
  else {
    __RNvMs5_NtCs3D23YHuNlAj_7deltadb18history_checkpointNtB5_21HistoryCheckpointText10text_bytes(v9,a3);
    v4 = *(unsigned long *)v9;
    v5 = *(unsigned long *)&v9[8];
    v6 = v44;
  }
  if (!v4) {
    *(unsigned long *)&a0[4] = v5;
    goto label_106182d08;
  }
  v2 = CONCAT44(v43,v18);
  v44 = v6; // branch-flip
  if (v1) {
    if (v1 != '\x02') {
      __RNvNtCs8Mbv00yxnRz_4core9panicking9panic_fmt("internal error: entered unreachable code: non-matching variants returned abovea text checkpoint inode skeleton has a fragment indexmapinternal error: entered unreachable code: expected a leaf nodeaccepted insertion ranges must lie on UTF-8 boundariesfailed to fill whole bufferTryFromIntErrorCowBTreeMapSummarylen",0x9d,0x109947a20);
    }
    __RNvNtNtCs8Mbv00yxnRz_4core3str8converts9from_utf8(v9,v5,v2);
    if (*(unsigned long *)v9 == 1) goto label_1061830e4;
    v8 = *(unsigned long *)&v9[8];
    v26 = CONCAT44(v43,v18);
    v18 = 0;
    v48 = 0;
    memcpy(&v9,&dat_106fe71f0,0x10);
    *(unsigned long *)v9 = __RNvXst_NtCs3D23YHuNlAj_7deltadb7storageINtB5_11StorageNodeINtNtCs2EvyNBZUBuT_17delta_collections5btree9BTreeNodeNtNtB7_5chunk9RopeChunkNtB5_16StorageAllocatorEEINtNtBZ_9allocator4NodeBU_E3newB7_(v9);
    *(unsigned long *)&v9[8] = 0;
    v45 = 0;
    __RNvMs1_NtCs3D23YHuNlAj_7deltadb4ropeINtB5_4RopeNtNtB7_7storage16StorageAllocatorE7replaceB7_(v9,0,0,v8,v26);
    *(unsigned int *)&v3[4] = v43;
    *(unsigned int *)v3 = v18;
    *(unsigned long *)&v3[8] = v44;
    memcpy(&v16,&v9,0x10);
    v39 = v45;
    __RNvXsk_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_5BTreeINtNtCs3D23YHuNlAj_7deltadb14fragment_index8FragmentNtNtB11_5delta7DeltaIdENtNtB11_7storage16StorageAllocatorENtNtCs8Mbv00yxnRz_4core5clone5Clone5cloneB11_(v9,&a1[0x18]);
    __RNvXsk_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_5BTreeINtNtCs3D23YHuNlAj_7deltadb14fragment_index10FragmentIdNtNtB11_5delta7DeltaIdENtNtB11_7storage16StorageAllocatorENtNtCs8Mbv00yxnRz_4core5clone5Clone5cloneB11_(v10,&a1[0x40]);
    __RNvXsk_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_5BTreeINtNtCs3D23YHuNlAj_7deltadb14fragment_index13FragmentAliasNtNtB11_5delta7DeltaIdENtNtB11_7storage16StorageAllocatorENtNtCs8Mbv00yxnRz_4core5clone5Clone5cloneB11_(v11,&a1[0x68]);
    __RNvXsk_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_5BTreeINtNtCs3D23YHuNlAj_7deltadb4seal21IndexedSealedIntervalNtNtB11_5delta7DeltaIdENtNtB11_7storage16StorageAllocatorENtNtCs8Mbv00yxnRz_4core5clone5Clone5cloneB11_(v12,&a1[0x90]);
    __RNvXsk_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_5BTreeINtNtCs3D23YHuNlAj_7deltadb4seal21IndexedSealedIntervalNtNtB11_5delta7DeltaIdENtNtB11_7storage16StorageAllocatorENtNtCs8Mbv00yxnRz_4core5clone5Clone5cloneB11_(v13,&a1[0xe0]);
    __RNvXsk_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_5BTreeNtNtCs3D23YHuNlAj_7deltadb4seal14ObservedSealIdNtNtB10_7storage16StorageAllocatorENtNtCs8Mbv00yxnRz_4core5clone5Clone5cloneB10_(v14,&a1[0xb8]);
    __RNvXsk_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_5BTreeINtNtCs3D23YHuNlAj_7deltadb4text11InsertionIdNtNtB11_5delta7DeltaIdENtNtB11_7storage16StorageAllocatorENtNtCs8Mbv00yxnRz_4core5clone5Clone5cloneB11_(v15,&a1[0x108]);
    memcpy(&v46,&v13,0x10);
    v47 = v42;
    __RNvMsf_NtCs3D23YHuNlAj_7deltadb13worktree_textINtB5_16WorktreeTextFileNtNtB7_7storage16StorageAllocatorE16materialize_ropeB7_(v13,&a1[0x18],v16);
    memcpy(&v7,&v9,0x10);
    memcpy(&v29,&v13,0x10);
    if (SUB168(*(unsigned __int128 *)v13,0)) { // branch-flip
      v34 = v40;
      v35 = v41;
      v36 = v42;
      v26 = *(unsigned long *)v9;
      v27 = *(unsigned long *)v9;
      v28 = *(unsigned long *)&v9[8];
      memcpy(&v17,&v18,0x108);
      __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtCs3D23YHuNlAj_7deltadb4rope4RopeNtNtBG_7storage16StorageAllocatorEEBG_(v16);
      memcpy(&v13,&v7,0x10);
      if (v26) {
        memcpy(v19,&v17,0x108);
        *(unsigned long *)&v37[8] = v35;
        *(unsigned long *)v37 = v34;
        v38 = v36;
        goto label_106183030;
      }
    }
    else {
      __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtCs3D23YHuNlAj_7deltadb14fragment_index13FragmentIndexNtNtBG_5delta7DeltaIdNtNtBG_7storage16StorageAllocatorEEBG_(v9);
      __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtCs3D23YHuNlAj_7deltadb4rope4RopeNtNtBG_7storage16StorageAllocatorEEBG_(v16);
    }
    v26 = SUB168(*(unsigned __int128 *)v13,8);
  }
  else {
    __RNvNtNtCs8Mbv00yxnRz_4core3str8converts9from_utf8(v9,v5,v2);
    if (!(*(unsigned int *)v9 & 1)) {
      v8 = *(unsigned long *)&v9[8];
      v26 = CONCAT44(v43,v18);
      __RNvXsk_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_5BTreeINtNtCs3D23YHuNlAj_7deltadb14fragment_index8FragmentNtNtB11_5delta7DeltaIdENtNtB11_7storage16StorageAllocatorENtNtCs8Mbv00yxnRz_4core5clone5Clone5cloneB11_(&v17,&a1[0x18]);
      __RNvXsk_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_5BTreeINtNtCs3D23YHuNlAj_7deltadb14fragment_index10FragmentIdNtNtB11_5delta7DeltaIdENtNtB11_7storage16StorageAllocatorENtNtCs8Mbv00yxnRz_4core5clone5Clone5cloneB11_(v20,&a1[0x40]);
      __RNvXsk_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_5BTreeINtNtCs3D23YHuNlAj_7deltadb14fragment_index13FragmentAliasNtNtB11_5delta7DeltaIdENtNtB11_7storage16StorageAllocatorENtNtCs8Mbv00yxnRz_4core5clone5Clone5cloneB11_(v21,&a1[0x68]);
      __RNvXsk_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_5BTreeINtNtCs3D23YHuNlAj_7deltadb4seal21IndexedSealedIntervalNtNtB11_5delta7DeltaIdENtNtB11_7storage16StorageAllocatorENtNtCs8Mbv00yxnRz_4core5clone5Clone5cloneB11_(v22,&a1[0x90]);
      __RNvXsk_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_5BTreeINtNtCs3D23YHuNlAj_7deltadb4seal21IndexedSealedIntervalNtNtB11_5delta7DeltaIdENtNtB11_7storage16StorageAllocatorENtNtCs8Mbv00yxnRz_4core5clone5Clone5cloneB11_(v9,&a1[0xe0]);
      __RNvXsk_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_5BTreeNtNtCs3D23YHuNlAj_7deltadb4seal14ObservedSealIdNtNtB10_7storage16StorageAllocatorENtNtCs8Mbv00yxnRz_4core5clone5Clone5cloneB10_(v23,&a1[0xb8]);
      __RNvXsk_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_5BTreeINtNtCs3D23YHuNlAj_7deltadb4text11InsertionIdNtNtB11_5delta7DeltaIdENtNtB11_7storage16StorageAllocatorENtNtCs8Mbv00yxnRz_4core5clone5Clone5cloneB11_(v24,&a1[0x108]);
      v31 = *(unsigned long *)v9;
      v32 = *(unsigned long *)&v9[8];
      v33 = v45;
      v18 = 0;
      v48 = 0;
      memcpy(&v9,&dat_106fe71f0,0x10);
      *(unsigned long *)v9 = __RNvXst_NtCs3D23YHuNlAj_7deltadb7storageINtB5_11StorageNodeINtNtCs2EvyNBZUBuT_17delta_collections5btree9BTreeNodeNtNtB7_5chunk9RopeChunkNtB5_16StorageAllocatorEEINtNtBZ_9allocator4NodeBU_E3newB7_(v9);
      *(unsigned long *)&v9[8] = 0;
      v45 = 0;
      __RNvMs1_NtCs3D23YHuNlAj_7deltadb4ropeINtB5_4RopeNtNtB7_7storage16StorageAllocatorE7replaceB7_(v9,0,0,v8,v26);
      *(unsigned int *)&v37[4] = v43;
      *(unsigned int *)v37 = v18;
      *(unsigned long *)&v37[8] = v44;
      v38 = v45;
      v27 = v17;
      v28 = v30;
      memcpy(&v29,&v9,0x10);
      memcpy(v19,v25,0x108);
label_106183030:
      if (*a1) { // branch-flip
        if (*a1 != '\x01') // branch-flip
          __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtCs3D23YHuNlAj_7deltadb13worktree_text16WorktreeTextFileNtNtBG_7storage16StorageAllocatorEEBG_(&a1[0x18]);
        else {
          __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtCs3D23YHuNlAj_7deltadb14fragment_index13FragmentIndexNtNtBG_5delta7DeltaIdNtNtBG_7storage16StorageAllocatorEEBG_(&a1[8]);
          __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtCs3D23YHuNlAj_7deltadb4rope4RopeNtNtBG_7storage16StorageAllocatorEEBG_(&a1[0x120]);
        }
      }
      else {
        __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueINtNtCs3D23YHuNlAj_7deltadb14fragment_index13FragmentIndexNtNtBG_5delta7DeltaIdNtNtBG_7storage16StorageAllocatorEEBG_(&a1[0x18]);
      }
      *a1 = '\x01';
      *(long *)&a1[8] = v27;
      *(unsigned long *)&a1[0x10] = v28;
      memcpy(&a1[0x18],v19,0x108);
      *(unsigned long *)&a1[0x120] = *(unsigned long *)v29;
      *(unsigned long *)&a1[0x128] = *(unsigned long *)&v29[8];
      *(char (*)[16])&a1[0x130] = *(unsigned __int128 *)v37;
      *(unsigned long *)&a1[0x140] = v38;
      *a0 = 0x100;
      (**(void **)(v4 + 0x20))(v6,v5,v2); // return-dupe
      return;
    }
label_1061830e4:
    v26 = __RINvXNtNtCs6SvTSpOxgPN_6anyhow7context3extNtNtNtCs8Mbv00yxnRz_4core3str5error9Utf8ErrorNtB3_8StdError11ext_contextReECs3D23YHuNlAj_7deltadb(&v9[8],"scratch buffer checkpoint text is not valid UTF-8internal error: entered unreachable code: non-matching variants returned abovea text checkpoint inode skeleton has a fragment indexmapinternal error: entered unreachable code: expected a leaf nodeaccepted insertion ranges must lie on UTF-8 boundariesfailed to fill whole bufferTryFromIntErrorCowBTreeMapSummarylen",0x31);
  }
  *(unsigned long *)&a0[4] = v26;
  *(char *)a0 = 1;
  (**(void **)(v4 + 0x20))(v6,v5,v2);
  return;
}
