// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <delta_app::model_providers::open_ai_subscribed::OpenAiSubscribedModelProvider>::model_list
// Address: 0x101c1de38; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

void __RNvMs_NtNtCsf6Ugp14WWaS_9delta_app15model_providers18open_ai_subscribedNtB4_29OpenAiSubscribedModelProvider10model_list(unsigned long *a0,void *a1,long a2)
{
  long v1; // stack - 0x40 | x8
  long v2; // tmp_ldxn | x8 | x9
  unsigned long v3; // x0
  long *v4; // x8 | x9
  unsigned __int128 v5; // x1:x0
  long v6; // stack - 0x38 | x9
  
  v5 = __RNvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9EntityMap10read_inner(a2 + 0x28,((unsigned int *)a1)[0x54],((unsigned int *)a1)[0x55]);
  if ((SUB168(v5,0)) && ((**(void **)(SUB168(v5,8) + 0x18))(&v1), v6 == 0x22a9e62a4aef519b && v1 == 0x24dcddb6fbfbadb6)) {
    if (*(char *)(SUB168(v5,0) + 0x491) == '\x01') {
      v3 = __RNvNtCsf6Ugp14WWaS_9delta_app15model_providers16empty_model_list();
      *a0 = 0;
      a0[1] = v3;
      return;
    }
    if (((unsigned int *)a1)[0x68] & 1) { // branch-flip
      v4 = ((long **)a1)[0x35];
      if ((!v4) || (v2 = *v4, *v4 = v2 + 1, 0 <= v2)) {
        a0[1] = (unsigned long)v4;
        a0[2] = 0xffffffffffffffff;
        *a0 = 1;
        return;
      }
    }
    else {
      v4 = ((long **)a1)[0x4a];
      v2 = *v4;
      *v4 = v2 + 1;
      if (0 <= v2) {
        *a0 = 0;
        a0[1] = (unsigned long)v4;
        return;
      }
    }
  }
  else {
    __RNvNtNtCsknDSj2gI8Pz_4gpui3app10entity_map18double_lease_panic("readdelta_app::cloud_session::CloudSessiondelta_app::repository_store::RepositoryStoredelta_app::model_providers::grok::auth::Stateentity released",4,"delta_app::cloud_session::CloudSessiondelta_app::repository_store::RepositoryStoredelta_app::model_providers::grok::auth::Stateentity released",0x26,0x1095e0888);
  }
  (*(void *)SoftwareBreakpoint(1,0x101c1df6c))(); // jump-as-call
  return;
}
