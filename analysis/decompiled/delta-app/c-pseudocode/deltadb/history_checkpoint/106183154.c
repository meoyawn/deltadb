// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <deltadb::history_checkpoint::CheckpointScratchBuffer>::to_text
// Address: 0x106183154; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RNvMs6_NtCs3D23YHuNlAj_7deltadb18history_checkpointNtB5_23CheckpointScratchBuffer7to_text(struct_16 *a0,char *a1)
{
  char v1 [40]; // stack - 0x198
  char v2 [40]; // stack - 0x170
  char v3 [40]; // stack - 0x148
  char v4 [40]; // stack - 0x120
  char v5 [16]; // q0 | stack - 0x58
  char v6 [40]; // stack - 0xf8
  char v7 [40]; // stack - 0xa8
  char v8 [40]; // stack - 0x80
  unsigned long v9; // x0
  char v10 [16]; // q0 | stack - 0x58 | stack - 0xd0
  char v11 [16]; // q1 | stack - 0x48 | stack - 0xc0
  unsigned long v12; // stack - 0x38 | stack - 0xb0 | x8
  char v13 [16]; // q1 | stack - 0x48
  unsigned long v14; // stack - 0x38 | x8
  
  if (*a1 == '\x01') {
    __RNvXsk_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_5BTreeINtNtCs3D23YHuNlAj_7deltadb14fragment_index8FragmentNtNtB11_5delta7DeltaIdENtNtB11_7storage16StorageAllocatorENtNtCs8Mbv00yxnRz_4core5clone5Clone5cloneB11_(v1,&a1[8]);
    __RNvXsk_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_5BTreeINtNtCs3D23YHuNlAj_7deltadb14fragment_index10FragmentIdNtNtB11_5delta7DeltaIdENtNtB11_7storage16StorageAllocatorENtNtCs8Mbv00yxnRz_4core5clone5Clone5cloneB11_(v2,&a1[0x30]);
    __RNvXsk_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_5BTreeINtNtCs3D23YHuNlAj_7deltadb14fragment_index13FragmentAliasNtNtB11_5delta7DeltaIdENtNtB11_7storage16StorageAllocatorENtNtCs8Mbv00yxnRz_4core5clone5Clone5cloneB11_(v3,&a1[0x58]);
    __RNvXsk_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_5BTreeINtNtCs3D23YHuNlAj_7deltadb4seal21IndexedSealedIntervalNtNtB11_5delta7DeltaIdENtNtB11_7storage16StorageAllocatorENtNtCs8Mbv00yxnRz_4core5clone5Clone5cloneB11_(v4,&a1[0x80]);
    __RNvXsk_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_5BTreeINtNtCs3D23YHuNlAj_7deltadb4seal21IndexedSealedIntervalNtNtB11_5delta7DeltaIdENtNtB11_7storage16StorageAllocatorENtNtCs8Mbv00yxnRz_4core5clone5Clone5cloneB11_(v5,&a1[0xd0]);
    __RNvXsk_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_5BTreeNtNtCs3D23YHuNlAj_7deltadb4seal14ObservedSealIdNtNtB10_7storage16StorageAllocatorENtNtCs8Mbv00yxnRz_4core5clone5Clone5cloneB10_(v6,&a1[0xa8]);
    __RNvXsk_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_5BTreeINtNtCs3D23YHuNlAj_7deltadb4text11InsertionIdNtNtB11_5delta7DeltaIdENtNtB11_7storage16StorageAllocatorENtNtCs8Mbv00yxnRz_4core5clone5Clone5cloneB11_(v7,&a1[0xf8]);
    memcpy(&v10,&v5,0x10);
    memcpy(&v11,&v13,0x10);
    v12 = v14;
    __RNvXsk_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_5BTreeNtNtCs3D23YHuNlAj_7deltadb5chunk9RopeChunkNtNtB10_7storage16StorageAllocatorENtNtCs8Mbv00yxnRz_4core5clone5Clone5cloneB10_(v8,&a1[0x120]);
    memcpy(a0,v1,0x140);
    return;
  }
  v9 = __RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtNtCs3D23YHuNlAj_7deltadb18history_checkpoint23MissingCheckpointObjectE4fromB1n_(&a1[2]);
  a0->field_0x0 = 0;
  a0->field_0x8 = v9;
  return;
}
