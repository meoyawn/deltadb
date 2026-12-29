// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <deltadb::git_attributes::PathAttributes>::conversion_mode
// Address: 0x105e28638; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

undefined16 __RNvMs1_NtCs3D23YHuNlAj_7deltadb14git_attributesNtB5_14PathAttributes15conversion_mode(void *a0,unsigned long a1,unsigned int a2)
{
  unsigned char v1; // w0 | w10 | w9
  char v2; // w8
  char v3 [16]; // x1:x0
  undefined8 v4; // x0
  char v5 [16]; // w1 | w2 | w9 | x1:x0
  undefined8 v6; // x0
  
  v1 = ((unsigned char *)a0)[0x33];
  if (((unsigned char *)a0)[0x32])
    v1 = ((unsigned char *)a0)[0x32];
  v2 = ((char *)a0)[0x31];
  if (a1 & 0xff) { // branch-flip
    if (((unsigned int)a1 & 0xff) != 1) { // branch-flip
      a2 = 0;
      if (v1 < 2) {
        if (v1) goto label_105e286f4;
        if (!v2)
          return ZEXT816(1);
        return ZEXT116(v2 == '\x02') << 0x40; // return-dupe
      }
    }
    else {
      a2 = 1;
      if (v1 <= 1) {
        if (v1) {
label_105e286f4:
          if (v2)
            a2 = v2 == '\x02';
          return ZEXT416(a2) << 0x40;
        }
        if (!v2) {
          *(unsigned long *)&v3[8] = 1;
          *(unsigned long *)v3 = 1;
          return *(unsigned __int128 *)v3;
        }
        return ZEXT116(v2 == '\x02') << 0x40;
      }
    }
  }
  else if (v1 <= 1) {
    if (v1) goto label_105e286f4;
    if (!v2) {
      v4 = 2;
      return v4;
    }
    return ZEXT116(v2 == '\x02') << 0x40;
  }
  if (v1 == 2) {
    v6 = 2;
    return v6;
  }
  if (v1 == 3) {
    if (v2)
      a2 = v2 == '\x02';
    *(unsigned int *)&v5[0xc] = 0;
    *(unsigned int *)&v5[8] = a2;
    *(unsigned long *)v5 = 1;
    return *(unsigned __int128 *)v5;
  }
  return ZEXT116(v2 == '\x02') << 0x40;
}
