// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <thread_view::ModelContextWindow>::for_model
// Address: 0x102647874; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMsn_Cs8IpwkmZUuEM_11thread_viewNtB5_18ModelContextWindow9for_model(mut a0: *mut u64, mut a1: *mut ())
{
  let mut v1: u32; // tmp
  let mut v2: u64; // x13 | x9
  let mut v3: u64; // x9
  let mut v4: u64; // x11
  
  v3 = *((a1 as i64 + 0x118) as *mut u64);
  v4 = *((a1 as i64 + 0x18) as *mut u64);
  v2 = 0;
  if v4 <= v3 {
    v2 = v3 - v4;
  }
  v1 = *((a1 as i64 + 0x10) as *mut u32) & (v4 != 0 && v4 < v3) as u32;
  if v1 == 0 {
    v2 = v3;
  }
  a0[1] = v4;
  a0[2] = v2;
  *a0 = v1 as u64;
  return;
}
