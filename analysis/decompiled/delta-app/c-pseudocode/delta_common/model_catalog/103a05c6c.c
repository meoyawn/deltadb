// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: delta_common::model_catalog::infer_vendor_from_model_id
// Address: 0x103a05c6c; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

unsigned int __RNvNtCs5yj3heXl1W2_12delta_common13model_catalog26infer_vendor_from_model_id(unsigned int *a0,unsigned long a1) // return-dupe x6
{
  unsigned int *v1; // x9
  unsigned int v2; // w11 | w12 | w8
  unsigned int v3; // w10 | w8 | w9
  unsigned int *v4; // x8
  
  if (6 <= a1) { // branch-flip
    if (*a0 == 0x75616c63 && *(short *)&a0[1] == 0x6564)
      return 0;
label_103a05ca8:
    if (*(short *)a0 == 0x7067 && ((char *)a0)[2] == 't')
      return 2;
    if (7 <= a1) { // branch-flip
      if (*a0 == 0x74616863 && *(int *)((long)a0 + 3) == 0x74706774)
        return 2;
    }
    else if (a1 <= 4) goto label_103a05d24;
    if (*a0 == 0x65646f63 && *(char *)&a0[1] == 'x')
      return 2;
  }
  else {
    if (3 <= a1) goto label_103a05ca8;
    if (!a1)
      return 0xff;
  }
label_103a05d24:
  v1 = (unsigned int *)((long)a0 + a1);
  v4 = (unsigned int *)((long)a0 + 1);
  v3 = *(unsigned char *)a0;
  if ('\0' <= (char)*(unsigned char *)a0) { // branch-flip
    if (v3 != 0x6f || v4 == v1) goto label_103a05e54;
  }
  else {
    v2 = ((unsigned char *)a0)[1] & 0x3f;
    if (0xe0 <= v3) { // branch-flip
      v2 = ((unsigned char *)a0)[2] & 0x3f | v2 << 6;
      if (0xf0 <= v3) { // branch-flip
        v4 = &a0[1];
        if ((((unsigned char *)a0)[3] & 0x3f | v2 << 6 | (v3 & 7) << 0x12) != 0x6f || v4 == v1) goto label_103a05e54;
      }
      else {
        v4 = (unsigned int *)((long)a0 + 3);
        if ((v2 | (v3 & 0x1f) << 0xc) != 0x6f || v4 == v1) goto label_103a05e54;
      }
    }
    else {
      v4 = (unsigned int *)((long)a0 + 2);
      if ((v2 | (v3 & 0x1f) << 6) != 0x6f || v4 == v1) goto label_103a05e54;
    }
  }
  v3 = *(unsigned char *)v4;
  if ((char)*(unsigned char *)v4 < '\0') {
    v2 = ((unsigned char *)v4)[1] & 0x3f;
    if (v3 <= 0xdf) {
      if ((v2 | (v3 & 0x1f) << 6) - 0x30 <= 9)
        return 2;
      goto label_103a05e54;
    }
    v2 = ((unsigned char *)v4)[2] & 0x3f | v2 << 6;
    if (0xf0 <= v3) {
      if ((((unsigned char *)v4)[3] & 0x3f | v2 << 6 | (v3 & 7) << 0x12) - 0x30 <= 9)
        return 2;
      goto label_103a05e54;
    }
    v3 = v2 | (v3 & 0x1f) << 0xc;
  }
  if (v3 - 0x30 <= 9)
    return 2;
label_103a05e54:
  if (6 <= a1) { // branch-flip
    if (*a0 == 0x696d6567 && *(short *)&a0[1] == 0x696e)
      return 3;
  }
  else if (a1 <= 3)
    return 0xff;
  v3 = (*a0 & 0xff00ff00) >> 8 | (*a0 & 0xff00ff) << 8;
  v2 = v3 >> 0x10 | v3 << 0x10;
  v3 = v2 < 0x67726f6b;
  if (0x67726f6c <= v2)
    v3 = 0xffffffff;
  if (!v3)
    return 4;
  return 0xffffffff;
}
