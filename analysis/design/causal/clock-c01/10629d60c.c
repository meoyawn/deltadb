// Generated c pseudocode; not original source.
// Address: 0x10629d60c; input SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
void __RNvMsp_NtCs3D23YHuNlAj_7deltadb5deltaNtB5_5Clock7observe(long *a0,unsigned long *a1)
{
  char v1; // w8
  unsigned long v2; // x8
  long v3; // x19
  char v4; // wzr
  
  v3 = *a0;
  if (*(char *)(v3 + 0x10)) { // branch-flip
    __RNvMs1_NtCs4pkbhdAeDpO_11parking_lot9raw_mutexNtB5_8RawMutex9lock_slow(v3 + 0x10,a1,0xffffffff);
    v2 = *a1;
    if (*(unsigned long *)(v3 + 0x18) <= v2) {
label_10629d684:
      *(unsigned long *)(v3 + 0x18) = v2 + 1;
      v1 = *(char *)(v3 + 0x10);
      if (v1 == '\x01')
        *(char *)(v3 + 0x10) = v4;
      goto label_10629d69c;
    }
  }
  else {
    *(char *)(v3 + 0x10) = '\x01';
    v2 = *a1;
    if (*(unsigned long *)(v3 + 0x18) <= v2) goto label_10629d684;
  }
  v1 = *(char *)(v3 + 0x10);
  if (v1 == '\x01')
    *(char *)(v3 + 0x10) = v4;
label_10629d69c:
  if (v1 != '\x01') {
    __RNvMs1_NtCs4pkbhdAeDpO_11parking_lot9raw_mutexNtB5_8RawMutex11unlock_slow(v3 + 0x10,0); // tail-call
    return;
  }
  return;
}
