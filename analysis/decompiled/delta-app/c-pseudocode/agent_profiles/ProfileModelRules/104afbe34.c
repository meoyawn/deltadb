// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <agent_profiles::ProfileModelRules>::choice_for_parent_provider
// Address: 0x104afbe34; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

long * __RNvMs4_CshTRkAf01xzq_14agent_profilesNtB5_17ProfileModelRules26choice_for_parent_provider(long *a0,void *a1,unsigned long a2)
{
  char v1; // w8 | w9
  long v2; // x28 | x8
  unsigned long v3; // x2 | x20 | x8
  long *v4; // stack - 0x68 | x0 | x24 | x8
  unsigned long v5; // x8
  unsigned short v6; // tmp
  int v7; // w0
  long v8; // x19 | x28 | x8
  long v9; // x22
  long v10; // x23
  long *v11; // x24
  unsigned long v12; // x25 | x26
  long v13; // x27
  
  v9 = a0[9];
  if (v9) {
    v10 = a0[10];
    while( true ) {
      v6 = *(unsigned short *)(v9 + 0x42a);
      v11 = (long *)(v9 + 200);
      v13 = v6 * 0x18UL;
      v12 = 0xffffffffffffffff;
      v8 = v9 + 8;
      do {
        if (!v13) {
          v12 = v6;
          goto label_104afbee0;
        }
        v2 = v8 + 0x18;
        v5 = *(unsigned long *)(v8 + 0x10);
        v3 = a2;
        if (v5 <= a2)
          v3 = v5;
        v7 = memcmp(a1,*(void **)(v8 + 8),v3);
        v8 = a2 - v5;
        if (v7)
          v8 = v7;
        v1 = 0 < v8;
        if (v8 <= -1)
          v1 = '\xff';
        v11 = &v11[9];
        v12 += 1;
        v13 -= 0x18;
        v8 = v2;
      } while (v1 == '\x01');
      if (!v1) goto label_104afbf04;
label_104afbee0:
      if (!v10) goto label_104afbefc;
      v9 = *(long *)(v9 + v12 * 8 + 0x430);
      v10 -= 1;
    }
  }
  v11 = NULL;
label_104afbf04:
  v4 = NULL;
  if (*a0 != -1)
    v4 = a0;
  if (v11)
    v4 = v11;
  return v4;
label_104afbefc:
  v11 = NULL;
  goto label_104afbf04;
}
