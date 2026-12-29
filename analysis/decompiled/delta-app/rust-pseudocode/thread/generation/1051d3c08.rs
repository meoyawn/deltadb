// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: thread::generation::advance_generation_epoch
// Address: 0x1051d3c08; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvNtCsd3o7nXBhynO_6thread10generation24advance_generation_epoch(mut a0: i64, mut a1: u64) -> i64
{
  let mut v1: i64; // x21 | x8
  let mut v2: i64; // x8
  
  v2 = *(__RNvMsr_NtCs3D23YHuNlAj_7deltadb6clientINtB5_8RegisteryE4readCsd3o7nXBhynO_6thread(a0 + 0x330) as *mut i64);
  v1 = v2 + 1;
  if v2 == -1 {
    v1 = -1;
  }
  __RNvMsr_NtCs3D23YHuNlAj_7deltadb6clientINtB5_8RegisteryE3setCsd3o7nXBhynO_6thread(a0 + 0x330,v1,a1);
  return v1;
}
