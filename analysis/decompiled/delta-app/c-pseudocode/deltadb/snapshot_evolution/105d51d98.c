// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <deltadb::snapshot_evolution::SnapshotEvolutionId>::from_bytes
// Address: 0x105d51d98; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RNvMNtCs3D23YHuNlAj_7deltadb18snapshot_evolutionNtB2_19SnapshotEvolutionId10from_bytes(struct_8 *a0)
{
  int v1; // stack - 0x60 | w8
  int v2 [5]; // stack - 0x40 | stack - 0x60 | w8
  unsigned long v3; // d0 | stack - 0x5c | stack - 0x70
  unsigned long v4; // q0 | stack - 0x54 | stack - 0x68
  unsigned long v5; // stack - 0x4c | x9
  unsigned int v6; // stack - 0x44 | w9
  unsigned long v7; // stack - 0x2c | stack - 0x4c | x9
  unsigned int v8; // stack - 0x24 | stack - 0x44 | w9
  
  __RNvMNtCsghpBqRFaYSg_4uuid7builderNtB4_4Uuid10from_slice(&v1);
  if (v1 == -1) {
    *(unsigned long *)a0->field_0x1 = v3;
    *(unsigned long *)((long)&a0->field_0x8 + 1) = v4;
    a0->field_0x0 = 0;
    return;
  }
  v7 = v5;
  v8 = v6;
  v2[0] = v1;
  a0->field_0x8 = __RNvXs_NtCs6SvTSpOxgPN_6anyhow5errorNtB6_5ErrorINtNtCs8Mbv00yxnRz_4core7convert4FromNtNtCsghpBqRFaYSg_4uuid5error5ErrorE4fromCs3D23YHuNlAj_7deltadb(v2);
  a0->field_0x0 = 1;
  return;
}
