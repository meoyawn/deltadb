// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: <thread_view::user_message_rail::UserMessageRail>::viewport_is_at_thread_end
// Address: 0x1029de85c; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

#[allow(non_snake_case, unused_mut, unused_variables, unused_parens, dead_code)]
unsafe fn __RNvMs3_NtCs8IpwkmZUuEM_11thread_view17user_message_railNtB5_15UserMessageRail25viewport_is_at_thread_end(mut a0: i64, mut a1: i64) -> u32
{
  let mut v1: i64; // stack - 0x40 | x8
  let mut v2: i64; // stack - 0xd8 | x8
  let mut v3: [u8; 112]; // stack - 0xb0
  let mut v4: u64; // x21
  let mut v5: [u8; 16]; // x1:x0
  let mut v6: u64; // stack - 0xd0
  let mut v7: i64; // stack - 0x38 | x9
  
  v5 = __RNvMs1_NtNtCsknDSj2gI8Pz_4gpui3app10entity_mapNtB5_9EntityMap10read_inner(a1 + 0x28,*((a0 + 0x14d0) as *mut u32),*((a0 + 0x14d4) as *mut u32));
  if (SUB168(v5,0) != 0 && ((**((SUB168(v5,8) + 0x18) as *mut *mut *const ()))(&mut v1), v7 == -0xc1040e2e837e64d && v1 == 0x752fbe3d67108bf1)) {
    __RNvMsf_CsjU9zNRQX3kr_7editor6NtB5_6Editor22last_prepaint_geometry(&mut v2,SUB168(v5,0));
    if v2 == -1 {
      return 0;
    }
    if v2 != 0 {
      __RNvCs1njKG4L9aB3_7___rustc14___rust_dealloc(v6,v2 * 0x58,8);
    }
    __RNvXsg_NtCs3fRkGY2FHAU_9hashbrown3rawINtB5_8RawTableTNtNtCsjU9zNRQX3kr_7editor68position16DocumentPositionNtBT_23SummaryTableHitGeometryEENtNtNtCs8Mbv00yxnRz_4core3ops4drop4Drop4dropCs8IpwkmZUuEM_11thread_view(v3);
    v4 = *((a0 + 0x1580) as *mut u64);
    if v4 >> 0x20 == 0 {
      v5 = __RNvMs3_NtCs8IpwkmZUuEM_11thread_view17user_message_railNtB5_15UserMessageRail13active_marker(a0,v4,a1);
      return SUB164(v5,0) & (SUB164(v5,8) == v4 as i32) as u32;
    }
    __RNvNtCs8Mbv00yxnRz_4core9panicking5panic(_assertion_failed__index____u32::MAX_as_usizeremote_terminal_control_channel_was_closed_before_resizethread_view::remote_terminalInsertionIdis_base_,0x2c,0x1096536f8);
  }
  __RNvNtNtCsknDSj2gI8Pz_4gpui3app10entity_map18double_lease_panic(_readthread_view::ThreadVieweditor6::Editordelta_common::model_registry::LanguageModelRegistrythread::actor_cache::ActorCacheinternal_error__entered_unreachable_code__timeline_free_common_ancestor_does_not_access_storageentity_releasedattempt_to_join_into_collection_with_len___usize::MAX_,4,_editor6::Editordelta_common::model_registry::LanguageModelRegistrythread::actor_cache::ActorCacheinternal_error__entered_unreachable_code__timeline_free_common_ancestor_does_not_access_storageentity_releasedattempt_to_join_into_collection_with_len___usize::MAX_,0xf,0x109651fc8); // warn: funcboundflow: fall-through reached the next function entry; truncating flow here
}
