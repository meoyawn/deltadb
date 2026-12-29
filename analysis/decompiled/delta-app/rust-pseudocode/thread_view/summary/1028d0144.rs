// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: thread_view::summary::soft_compaction_maximum_bytes
// Address: 0x1028d0144; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvNtCs8IpwkmZUuEM_11thread_view7summary29soft_compaction_maximum_bytes(mut a0: u64, mut a1: u64) -> u64
{
  let mut v1: i64; // stack - 0x140 | x8
  let mut v2: i64; // stack - 0x138 | x8
  let mut v3: u64; // stack - 0x130 | x1
  let mut v4: u64; // stack - 0x128 | x2
  let mut v5: u64; // stack - 0x120 | x0
  let mut v6: u8; // stack - 0xe8 | w20
  
  __RNvMs7_NtCsd3o7nXBhynO_6thread10subthreadsNtB7_6Thread6parent(&mut v1);
  if v1 != -1 {
    if v1 == 3 {
      (**((v2 + 0x20) as *mut *mut *const ()))(v5,v3,v4);
    }
    if v6 != b'\0' {
      if 0x1f400 <= a1 {
        a1 = 0x1f400;
      }
      return a1;
    }
  }
  if 0x10000 <= a1 {
    a1 = 0x10000;
  }
  return a1;
}
