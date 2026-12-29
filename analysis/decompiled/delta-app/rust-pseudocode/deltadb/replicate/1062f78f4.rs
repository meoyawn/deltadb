// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <deltadb::replicate::TypeRegistry>::collect_all_schemas
// Address: 0x1062f78f4; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMsa_NtCs3D23YHuNlAj_7deltadb9replicateNtB5_12TypeRegistry19collect_all_schemas(mut a0: *mut (), mut a1: u64) // return-dupe
{
  let mut v1: i64; // stack - 0x48 | x8
  let mut v2: *mut u64; // x20
  let mut v3: i64; // x21
  let mut v4: u64; // stack - 0x40 | x3
  let mut v5: u64; // stack - 0x38 | x4
  
  if *((a0 as i64 + 0x10) as *mut i64) == 0 {
    return;
  }
  v2 = *((a0 as i64 + 8) as *mut *mut u64);
  v3 = *((a0 as i64 + 0x10) as *mut i64) * 0x48;
  loop {
    (*(v2[6] as *mut *const ()))(&mut v1,a1);
    if 0 <= v1 {
      __RNvMs2_NtCscrEF41KkH36_9versioned6schemaNtB5_15SchemaCollector13register_root(a1,*v2,v2[1],v4,v5);
    }
    v2 = &mut v2[9];
    __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCscrEF41KkH36_9versioned6schema6SchemaECs3D23YHuNlAj_7deltadb(&mut v1);
    v3 -= 0x48;
    if !(v3 != 0) {
      break;
    }
  }
  return;
}
