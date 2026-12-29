// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <agent::RequestItemField>::parse
// Address: 0x103564908; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

unsigned long __RNvMs9_CsdNV5Aq88hmr_5agentNtB5_16RequestItemField5parse(struct_13 *a0,long a1) // return-dupe x2
{
  if (a1 == 0x11) {
    if ((a0->field_0x0 == 0x6574707972636e65 && a0->field_0x8 == 0x6e65746e6f635f64) && a0->field_0x10 == 't')
      return 1;
    return 2;
  }
  if (a1 == 6) {
    if (*(int *)&a0->field_0x0 == 0x7074756f && ((short *)&a0->field_0x0)[2] == 0x7475)
      return 0;
    return 2;
  }
  return 2;
}
