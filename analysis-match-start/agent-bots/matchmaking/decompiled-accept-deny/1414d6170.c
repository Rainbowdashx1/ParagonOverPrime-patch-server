// Entry: 1414d6170
// Requested addresses: 1414d6170
// Status: ok

void FUN_1414d6170(longlong *param_1)

{
  longlong lVar1;
  undefined8 *puVar2;
  undefined8 uVar3;
  undefined1 auStackX_8 [8];
  
  lVar1 = FUN_1419f9b10();
  if (lVar1 != 0) {
    FUN_1419cc8a0(lVar1,2);
  }
  lVar1 = (**(code **)(*param_1 + 0x160))(param_1);
  if (*(longlong *)(lVar1 + 0x180) == 0) {
    uVar3 = *(undefined8 *)(lVar1 + 0x368);
  }
  else {
    uVar3 = *(undefined8 *)(*(longlong *)(lVar1 + 0x180) + 0xd0);
  }
  lVar1 = func_0x0001439ece80(uVar3,param_1 + 0x5a);
  if (lVar1 != 0) {
    FUN_1439f2090(uVar3,param_1[0x5a]);
  }
  param_1[0x5a] = 0;
  *(undefined1 *)(param_1[0x28] + 0x28) = 0;
  *(undefined1 *)(param_1[0x28] + 0x29) = 0;
  *(undefined1 *)(param_1[0x28] + 0x2a) = 0;
  *(undefined1 *)(param_1[0x28] + 0x2b) = 1;
  puVar2 = (undefined8 *)FUN_141d7df70(auStackX_8,&UNK_144b7e078,1);
  uVar3 = FUN_1415349d0(param_1);
  FUN_141553100(uVar3,*puVar2);
  return;
}


