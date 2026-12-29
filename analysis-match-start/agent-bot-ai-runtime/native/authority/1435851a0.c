// Entry: 1435851a0
// Status: ok

void FUN_1435851a0(longlong *param_1)

{
  char cVar1;
  longlong lVar2;
  
  cVar1 = func_0x000140b2ba20(param_1 + 0x4b,0);
  if (cVar1 != '\0') {
    lVar2 = func_0x000141f8b2c0(param_1 + 0x4b);
    if (param_1[0x4a] != lVar2) {
      lVar2 = func_0x000141f8b2c0(param_1 + 0x4b);
      if (*(longlong **)(lVar2 + 600) == param_1) {
        lVar2 = func_0x000141f8b2c0(param_1 + 0x4b);
        *(undefined8 *)(lVar2 + 600) = 0;
      }
    }
  }
  FUN_141f88ac0(param_1 + 0x4b,param_1[0x4a]);
                    /* WARNING: Could not recover jumptable at 0x00014358522a. Too many branches */
                    /* WARNING: Treating indirect jump as call */
  (**(code **)(*param_1 + 0x6b0))(param_1,param_1[0x4a]);
  return;
}


