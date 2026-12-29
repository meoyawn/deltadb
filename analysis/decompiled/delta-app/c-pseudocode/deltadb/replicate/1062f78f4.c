// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <deltadb::replicate::TypeRegistry>::collect_all_schemas
// Address: 0x1062f78f4; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RNvMsa_NtCs3D23YHuNlAj_7deltadb9replicateNtB5_12TypeRegistry19collect_all_schemas(void *a0,unsigned long a1) // return-dupe
{
  long v1; // stack - 0x48 | x8
  unsigned long *v2; // x20
  long v3; // x21
  unsigned long v4; // stack - 0x40 | x3
  unsigned long v5; // stack - 0x38 | x4
  
  if (!((long *)a0)[2])
    return;
  v2 = ((unsigned long **)a0)[1];
  v3 = ((long *)a0)[2] * 0x48;
  do {
    (*(void *)v2[6])(&v1,a1);
    if (0 <= v1)
      __RNvMs2_NtCscrEF41KkH36_9versioned6schemaNtB5_15SchemaCollector13register_root(a1,*v2,v2[1],v4,v5);
    v2 = &v2[9];
    __RINvNtCs8Mbv00yxnRz_4core3ptr9drop_glueNtNtCscrEF41KkH36_9versioned6schema6SchemaECs3D23YHuNlAj_7deltadb(&v1);
    v3 -= 0x48;
  } while (v3);
  return;
}
