// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: delta_app::model_usage::opencode_prices::vendor_identity
// Address: 0x100f21760; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RNvNtNtCs8hsSsqM5tuH_9delta_app11model_usage15opencode_prices15vendor_identity(unsigned long *a0,long *a1,long a2,void *a3,unsigned long a4)
{
  bool v1; // tmp
  long *v2; // x1 | x9
  char *v3; // x8
  unsigned long v4; // x9
  long v5; // x9
  unsigned long v6; // x19
  unsigned long v7; // x20
  
  if (a2 != 0xb) { // branch-flip
    if ((a2 != 8) || (*a1 != 0x65646f636e65706f)) goto label_100f21828;
    v3 = "zen/Uuidcopy";
    v7 = 4;
    v6 = a4 - 4;
    if (a4 <= 3) goto label_100f21828;
  }
  else {
    if (*a1 != 0x65646f636e65706f || *(long *)((long)a1 + 3) != 0x6f672d65646f636e) goto label_100f21828;
    v3 = "go/";
    v7 = 3;
    v6 = a4 - 3;
    if (a4 <= 2) goto label_100f21828;
  }
  if (memcmp(v3,a3,v7)) {
label_100f21828:
    *a0 = 0;
    return;
  }
  v2 = (long *)((long)a3 + v7);
  if (5 <= v6) { // branch-flip
    if (*(int *)((long)a3 + (a4 - 5)) == 0x6572662d && ((char *)a3)[a4 - 1] == 'e') goto label_100f21828;
    if (v6 <= 6) {
      if (*(int *)v2 != 0x2d747067) {
label_100f21910:
        if (*(int *)v2 != 0x6b6f7267 || ((char *)v2)[4] != '-') {
          __RNvNtNtCs8hsSsqM5tuH_9delta_app11model_usage13vendor_prices15vendor_identity(a0,v2,v6); // tail-call, return-dupe
          return;
        }
        v3 = "x_aiIdleTypelogoicondockfastteamhookPanecostnodeqwenmetazen/Uuidcopy";
        v4 = 4;
        goto label_100f21974;
      }
      goto label_100f21948;
    }
    if (*(int *)v2 == 0x75616c63 && *(int *)((long)v2 + 3) == 0x2d656475) {
      v3 = "anthropicopencode";
      v4 = 9;
      goto label_100f21974;
    }
    if (*(int *)v2 == 0x2d747067) goto label_100f21948;
    if (*(int *)v2 != 0x696d6567 || *(int *)((long)v2 + 3) != 0x2d696e69) goto label_100f21910;
    if (v6 == 0xe) {
      if (*v2 == 0x332d696e696d6567 && *(long *)((long)v2 + 6) == 0x6f72702d312e332d) {
        v3 = &dat_107bb6742;
        v4 = 6;
        v6 = 0x16;
        v2 = (long *)0x107bb726b;
        goto label_100f21974;
      }
      v5 = *v2;
      v1 = *(long *)((long)v2 + 6) == 0x6873616c662d332d;
      if (v5 == 0x332d696e696d6567 && v1)
        v2 = (long *)0x107bb728f;
      v6 = 0xe;
      if (v5 == 0x332d696e696d6567 && v1)
        v6 = 0x16;
    }
    v3 = &dat_107bb6742;
  }
  else {
    if ((v6 != 4) || (*(int *)v2 != 0x2d747067)) {
      __RNvNtNtCs8hsSsqM5tuH_9delta_app11model_usage13vendor_prices15vendor_identity(a0,v2,v6);
      return;
    }
label_100f21948:
    v3 = &dat_107814a0d;
  }
  v4 = 6;
label_100f21974:
  *a0 = (unsigned long)v3;
  a0[1] = v4;
  a0[2] = (unsigned long)v2;
  a0[3] = v6;
  return;
}
