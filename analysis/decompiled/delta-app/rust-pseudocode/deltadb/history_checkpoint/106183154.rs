// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <deltadb::history_checkpoint::CheckpointScratchBuffer>::to_text
// Address: 0x106183154; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMs6_NtCs3D23YHuNlAj_7deltadb18history_checkpointNtB5_23CheckpointScratchBuffer7to_text(mut a0: *mut struct_16, mut a1: *mut u8)
{
  let mut v1: [u8; 40]; // stack - 0x198
  let mut v2: [u8; 40]; // stack - 0x170
  let mut v3: [u8; 40]; // stack - 0x148
  let mut v4: [u8; 40]; // stack - 0x120
  let mut v5: [u8; 16]; // q0 | stack - 0x58
  let mut v6: [u8; 40]; // stack - 0xf8
  let mut v7: [u8; 40]; // stack - 0xa8
  let mut v8: [u8; 40]; // stack - 0x80
  let mut v9: u64; // x0
  let mut v10: [u8; 16]; // q0 | stack - 0x58 | stack - 0xd0
  let mut v11: [u8; 16]; // q1 | stack - 0x48 | stack - 0xc0
  let mut v12: u64; // stack - 0x38 | stack - 0xb0 | x8
  let mut v13: [u8; 16]; // q1 | stack - 0x48
  let mut v14: u64; // stack - 0x38 | x8
  
  if *a1 == 0x1 {
    __RNvXsk_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_5BTreeINtNtCs3D23YHuNlAj_7deltadb14fragment_index8FragmentNtNtB11_5delta7DeltaIdENtNtB11_7storage16StorageAllocatorENtNtCs8Mbv00yxnRz_4core5clone5Clone5cloneB11_(v1,&mut a1[8]);
    __RNvXsk_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_5BTreeINtNtCs3D23YHuNlAj_7deltadb14fragment_index10FragmentIdNtNtB11_5delta7DeltaIdENtNtB11_7storage16StorageAllocatorENtNtCs8Mbv00yxnRz_4core5clone5Clone5cloneB11_(v2,&mut a1[0x30]);
    __RNvXsk_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_5BTreeINtNtCs3D23YHuNlAj_7deltadb14fragment_index13FragmentAliasNtNtB11_5delta7DeltaIdENtNtB11_7storage16StorageAllocatorENtNtCs8Mbv00yxnRz_4core5clone5Clone5cloneB11_(v3,&mut a1[0x58]);
    __RNvXsk_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_5BTreeINtNtCs3D23YHuNlAj_7deltadb4seal21IndexedSealedIntervalNtNtB11_5delta7DeltaIdENtNtB11_7storage16StorageAllocatorENtNtCs8Mbv00yxnRz_4core5clone5Clone5cloneB11_(v4,&mut a1[0x80]);
    __RNvXsk_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_5BTreeINtNtCs3D23YHuNlAj_7deltadb4seal21IndexedSealedIntervalNtNtB11_5delta7DeltaIdENtNtB11_7storage16StorageAllocatorENtNtCs8Mbv00yxnRz_4core5clone5Clone5cloneB11_(v5,&mut a1[0xd0]);
    __RNvXsk_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_5BTreeNtNtCs3D23YHuNlAj_7deltadb4seal14ObservedSealIdNtNtB10_7storage16StorageAllocatorENtNtCs8Mbv00yxnRz_4core5clone5Clone5cloneB10_(v6,&mut a1[0xa8]);
    __RNvXsk_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_5BTreeINtNtCs3D23YHuNlAj_7deltadb4text11InsertionIdNtNtB11_5delta7DeltaIdENtNtB11_7storage16StorageAllocatorENtNtCs8Mbv00yxnRz_4core5clone5Clone5cloneB11_(v7,&mut a1[0xf8]);
    v10._0_16_ = v5._0_16_;
    v11._0_16_ = v13._0_16_;
    v12 = v14;
    __RNvXsk_NtCs2EvyNBZUBuT_17delta_collections5btreeINtB5_5BTreeNtNtCs3D23YHuNlAj_7deltadb5chunk9RopeChunkNtNtB10_7storage16StorageAllocatorENtNtCs8Mbv00yxnRz_4core5clone5Clone5cloneB10_(v8,&mut a1[0x120]);
    memcpy(a0,v1,0x140);
    return;
  }
  v9 = __RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtNtCs3D23YHuNlAj_7deltadb18history_checkpoint23MissingCheckpointObjectE4fromB1n_(&mut a1[2]);
  (*a0).field_0x0 = 0;
  (*a0).field_0x8 = v9;
  return;
}
