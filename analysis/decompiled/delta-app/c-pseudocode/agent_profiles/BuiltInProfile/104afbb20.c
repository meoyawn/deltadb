// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <agent_profiles::BuiltInProfile>::from_id
// Address: 0x104afbb20; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

unsigned long __RNvMs1_CshTRkAf01xzq_14agent_profilesNtB5_14BuiltInProfile7from_id(unsigned long *a0,long a1) // return-dupe x3
{
  unsigned long v1; // tmp
  unsigned int v2; // w8
  unsigned long v3; // x8
  
  if (a1 == 5) {
    v3 = ((unsigned long)*(undefined5 *)a0 & 0xff00ff00ff00ff00) >> 8 | ((unsigned long)*(undefined5 *)a0 & 0xff00ff00ff00ff) << 8;
    v1 = v3 & 0xffff0000ffff;
    v3 = v1 >> 0x10 | ((v3 & 0xffff0000ffff0000) >> 0x10 | v1 << 0x10) << 0x20;
    v2 = v3 < 0x73636f7574000000;
    if (0x73636f7574000001 <= v3)
      v2 = 0xffffffff;
    if (v2)
      return 0xff;
    return 1;
  }
  if (a1 != 8) {
    if (a1 != 6)
      return 0xff;
    v3 = ((unsigned long)*(undefined6 *)a0 & 0xff00ff00ff00ff00) >> 8 | ((unsigned long)*(undefined6 *)a0 & 0xff00ff00ff00ff) << 8;
    v1 = v3 & 0xffff0000ffff;
    v3 = v1 >> 0x10 | ((v3 & 0xffff0000ffff0000) >> 0x10 | v1 << 0x10) << 0x20;
    v2 = v3 < 0x776f726b65720000;
    if (0x776f726b65720001 <= v3)
      v2 = 0xffffffff;
    if (v2)
      return 0xff;
    return 0;
  }
  v3 = (*a0 & 0xff00ff00ff00ff00) >> 8 | (*a0 & 0xff00ff00ff00ff) << 8;
  v3 = (v3 & 0xffff0000ffff0000) >> 0x10 | (v3 & 0xffff0000ffff) << 0x10;
  v3 = v3 >> 0x20 | v3 << 0x20;
  v2 = v3 < 0x7265766965776572;
  if (0x7265766965776573 <= v3)
    v2 = 0xffffffff;
  if (v2)
    return 0xff;
  return 2;
}
