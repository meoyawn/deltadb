// Kuna 1.906 unsafe Rust pseudocode, not original or necessarily buildable source.
// Binary SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// Address: 0x105d535c4
// Symbol: __RNvMs15_NtCs3D23YHuNlAj_7deltadb7historyINtB6_15HistorySnapshotNtNtB8_7storage16StorageAllocatorNtB6_19DurableWorktreeFileE11apply_deltaB8_
// Demangled: <deltadb::history::HistorySnapshot<deltadb::storage::StorageAllocator, deltadb::history::DurableWorktreeFile>>::apply_delta

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMs15_NtCs3D23YHuNlAj_7deltadb7historyINtB6_15HistorySnapshotNtNtB8_7storage16StorageAllocatorNtB6_19DurableWorktreeFileE11apply_deltaB8_(mut a0: u64, mut a1: u64, mut a2: u64, mut a3: *mut i64)
{
  let mut v1: i64; // x8 | x9
  
  v1 = *a3;
  if 0 <= v1 {
    v1 = 0x12;
  }
  (*((*((v1 * 2 + 0x1091d78bc) as *mut u16) as u64 * 4 + 0x105d53654) as *mut *const ()))(0); // jump-as-call
  return;
}