// GENERATED PSEUDOCODE, NOT ORIGINAL SOURCE OR A WORKING IMPLEMENTATION.
// Symbol: delta_settings::validate_runner_environment_variable
// Address: 0x104a5fbc8; SHA-256: 50fd201d18111d78c0bf9873e6b8c237f17e78470b6419689892710533a1c4aa
// See manifest.json for failures and unresolved control flow.

unsigned long __RNvCse8sEpx4w0MC_14delta_settings36validate_runner_environment_variable(unsigned char *a0,long a1,char *a2,unsigned long a3) // return-dupe x2
{
  unsigned char v1; // w10 | w8
  char *v2; // x2
  
  if (!a1) {
    return __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error3msgReECse8sEpx4w0MC_14delta_settings("Environment variable names must start with a letter or underscore and contain only letters, digits, and underscores.called `Result::unwrap()` on an `Err` valueacceptaccept-charsetaccept-encodingaccept-languageaccept-rangesaccess-control-allow-credentialsaccess-control-allow-headersaccess-control-allow-methodsaccess-control-allow-originaccess-control-expose-headersaccess-control-max-ageaccess-control-request-headersaccess-control-request-methodageallowalt-svcauthorizationcache-controlcache-statuscdn-cache-controlconnectioncontent-dispositioncontent-lengthcontent-rangecontent-security-policycontent-security-policy-report-onlycontent-typecookiedntexpectexpiresforwardedif-modified-sinceif-none-matchif-unmodified-sincelast-modifiedmax-forwardsoriginpragmaproxy-authenticateproxy-authorizationpublic-key-pinspublic-key-pins-report-onlyrangerefererreferrer-policyrefreshretry-aftersec-websocket-acceptsec-websocket-extensionssec-websocket-keysec-websocket-protocolsec-websocket-versionserverset-cookiestrict-transport-securitytetrailertransfer-encodinguser-agentupgradeupgrade-insecure-requestsviawarningx-content-type-optionsx-dns-prefetch-controlx-frame-optionscustom provider name must not be empty",0x74); // tail-call, return-dupe
  }
  v1 = *a0;
  if (0x1a <= (unsigned int)v1 - 0x41) {
    if (0x61 <= v1) { // branch-flip
      if (0x7b <= v1) {
        return __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error3msgReECse8sEpx4w0MC_14delta_settings("Environment variable names must start with a letter or underscore and contain only letters, digits, and underscores.called `Result::unwrap()` on an `Err` valueacceptaccept-charsetaccept-encodingaccept-languageaccept-rangesaccess-control-allow-credentialsaccess-control-allow-headersaccess-control-allow-methodsaccess-control-allow-originaccess-control-expose-headersaccess-control-max-ageaccess-control-request-headersaccess-control-request-methodageallowalt-svcauthorizationcache-controlcache-statuscdn-cache-controlconnectioncontent-dispositioncontent-lengthcontent-rangecontent-security-policycontent-security-policy-report-onlycontent-typecookiedntexpectexpiresforwardedif-modified-sinceif-none-matchif-unmodified-sincelast-modifiedmax-forwardsoriginpragmaproxy-authenticateproxy-authorizationpublic-key-pinspublic-key-pins-report-onlyrangerefererreferrer-policyrefreshretry-aftersec-websocket-acceptsec-websocket-extensionssec-websocket-keysec-websocket-protocolsec-websocket-versionserverset-cookiestrict-transport-securitytetrailertransfer-encodinguser-agentupgradeupgrade-insecure-requestsviawarningx-content-type-optionsx-dns-prefetch-controlx-frame-optionscustom provider name must not be empty",0x74);
      }
    }
    else if (v1 != 0x5f) {
      return __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error3msgReECse8sEpx4w0MC_14delta_settings("Environment variable names must start with a letter or underscore and contain only letters, digits, and underscores.called `Result::unwrap()` on an `Err` valueacceptaccept-charsetaccept-encodingaccept-languageaccept-rangesaccess-control-allow-credentialsaccess-control-allow-headersaccess-control-allow-methodsaccess-control-allow-originaccess-control-expose-headersaccess-control-max-ageaccess-control-request-headersaccess-control-request-methodageallowalt-svcauthorizationcache-controlcache-statuscdn-cache-controlconnectioncontent-dispositioncontent-lengthcontent-rangecontent-security-policycontent-security-policy-report-onlycontent-typecookiedntexpectexpiresforwardedif-modified-sinceif-none-matchif-unmodified-sincelast-modifiedmax-forwardsoriginpragmaproxy-authenticateproxy-authorizationpublic-key-pinspublic-key-pins-report-onlyrangerefererreferrer-policyrefreshretry-aftersec-websocket-acceptsec-websocket-extensionssec-websocket-keysec-websocket-protocolsec-websocket-versionserverset-cookiestrict-transport-securitytetrailertransfer-encodinguser-agentupgradeupgrade-insecure-requestsviawarningx-content-type-optionsx-dns-prefetch-controlx-frame-optionscustom provider name must not be empty",0x74);
    }
  }
  do {
    a0 = &a0[1];
    a1 -= 1;
    if (!a1) {
      if (0x10 <= a3) { // branch-flip
        if (__RNvNtNtCs8Mbv00yxnRz_4core5slice6memchr14memchr_aligned(0,a2,a3) != 1)
          return 0;
      }
      else {
        if (!a3)
          return 0;
        while (v2 = &a2[1], *a2) {
          a3 -= 1;
          a2 = v2;
          if (!a3)
            return 0;
        }
      }
      return __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error3msgReECse8sEpx4w0MC_14delta_settings("Environment variable values cannot contain a NUL character.Environment variable names must start with a letter or underscore and contain only letters, digits, and underscores.called `Result::unwrap()` on an `Err` valueacceptaccept-charsetaccept-encodingaccept-languageaccept-rangesaccess-control-allow-credentialsaccess-control-allow-headersaccess-control-allow-methodsaccess-control-allow-originaccess-control-expose-headersaccess-control-max-ageaccess-control-request-headersaccess-control-request-methodageallowalt-svcauthorizationcache-controlcache-statuscdn-cache-controlconnectioncontent-dispositioncontent-lengthcontent-rangecontent-security-policycontent-security-policy-report-onlycontent-typecookiedntexpectexpiresforwardedif-modified-sinceif-none-matchif-unmodified-sincelast-modifiedmax-forwardsoriginpragmaproxy-authenticateproxy-authorizationpublic-key-pinspublic-key-pins-report-onlyrangerefererreferrer-policyrefreshretry-aftersec-websocket-acceptsec-websocket-extensionssec-websocket-keysec-websocket-protocolsec-websocket-versionserverset-cookiestrict-transport-securitytetrailertransfer-encodinguser-agentupgradeupgrade-insecure-requestsviawarningx-content-type-optionsx-dns-prefetch-controlx-frame-optionscustom provider name must not be empty",0x3b); // tail-call
    }
    v1 = *a0;
  } while ((v1 == 0x5f || 0xfffffff5 < (unsigned int)v1 - 0x3a) || 0xffffffe5 < (v1 & 0xffffffdf) - 0x5b);
  return __RINvMNtCs6SvTSpOxgPN_6anyhow5errorNtB5_5Error3msgReECse8sEpx4w0MC_14delta_settings("Environment variable names must start with a letter or underscore and contain only letters, digits, and underscores.called `Result::unwrap()` on an `Err` valueacceptaccept-charsetaccept-encodingaccept-languageaccept-rangesaccess-control-allow-credentialsaccess-control-allow-headersaccess-control-allow-methodsaccess-control-allow-originaccess-control-expose-headersaccess-control-max-ageaccess-control-request-headersaccess-control-request-methodageallowalt-svcauthorizationcache-controlcache-statuscdn-cache-controlconnectioncontent-dispositioncontent-lengthcontent-rangecontent-security-policycontent-security-policy-report-onlycontent-typecookiedntexpectexpiresforwardedif-modified-sinceif-none-matchif-unmodified-sincelast-modifiedmax-forwardsoriginpragmaproxy-authenticateproxy-authorizationpublic-key-pinspublic-key-pins-report-onlyrangerefererreferrer-policyrefreshretry-aftersec-websocket-acceptsec-websocket-extensionssec-websocket-keysec-websocket-protocolsec-websocket-versionserverset-cookiestrict-transport-securitytetrailertransfer-encodinguser-agentupgradeupgrade-insecure-requestsviawarningx-content-type-optionsx-dns-prefetch-controlx-frame-optionscustom provider name must not be empty",0x74);
}
