// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <delta_common::fuzzy_match::PathMatchCandidate>::new
// Address: 0x103b4d4a0; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMs8_NtCs5yj3heXl1W2_12delta_common11fuzzy_matchNtB5_18PathMatchCandidate3new(mut a0: *mut i64, mut a1: i64, mut a2: i64, mut a3: i64, mut a4: i64)
{
  let mut v1: i64; // stack - 0x38 | x8
  
  v1 = 0;
  if (a3 != 0 && (a4 != 0)) {
    __RINvXs_NtCs5yj3heXl1W2_12delta_common11fuzzy_matchNtB5_7CharBagINtNtNtNtCs8Mbv00yxnRz_4core4iter6traits7collect6ExtendcE6extendNtNtNtB18_3str4iter5CharsEB7_(&mut v1,a3,a3 + a4);
  }
  __RINvXs_NtCs5yj3heXl1W2_12delta_common11fuzzy_matchNtB5_7CharBagINtNtNtNtCs8Mbv00yxnRz_4core4iter6traits7collect6ExtendcE6extendNtNtNtB18_3str4iter5CharsEB7_(&mut v1,a1,a1 + a2);
  *a0 = a1;
  a0[1] = a2;
  a0[2] = v1;
  return;
}
