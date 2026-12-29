// Entry: 143d9afa0
// Status: ok

ulonglong FUN_143d9afa0(longlong *param_1,longlong param_2,longlong *param_3)

{
  ulonglong uVar1;
  byte bVar2;
  ulonglong in_RAX;
  undefined8 uVar3;
  longlong lVar4;
  ulonglong *puVar5;
  undefined1 auStackX_10 [8];
  undefined1 auStack_48 [8];
  longlong *plStack_40;
  ulonglong uStack_38;
  undefined4 uStack_30;
  undefined1 uStack_28;
  undefined8 uStack_20;
  undefined8 uStack_18;
  
  if (param_2 == 0) {
    return in_RAX & 0xffffffffffffff00;
  }
  uVar3 = FUN_143e08790();
  lVar4 = (**(code **)(*param_1 + 0x620))(param_1,uVar3);
  param_1[0x5f] = lVar4;
  if (lVar4 == 0) {
    puVar5 = (ulonglong *)FUN_141d7e0a0(auStackX_10,&UNK_144f27680,1);
    uVar1 = *puVar5;
    bVar2 = func_0x000141d81700(uVar1 & 0xffffffff,0);
    if (((int)(uVar1 >> 0x20) == 0 & bVar2) != 0) {
      FUN_141f66ea0(param_1,&UNK_1444f7b60);
    }
    uVar3 = FUN_143e08790();
    FUN_141f63d70(auStack_48,uVar3);
    uStack_30 = 0;
    uStack_20 = 0;
    uStack_28 = 0;
    uStack_18 = 0;
    plStack_40 = param_1;
    uStack_38 = uVar1;
    lVar4 = FUN_141f7c930(auStack_48);
    param_1[0x5f] = lVar4;
    if (lVar4 != 0) {
      (**(code **)(*param_1 + 0x7d8))(param_1,lVar4,param_2);
      FUN_1434dd7f0(param_1[0x5f]);
    }
  }
  else if ((*(longlong *)(lVar4 + 0xc0) == 0) || (*(longlong *)(lVar4 + 0xc0) != param_2)) {
    (**(code **)(*param_1 + 0x7d8))(param_1,lVar4,param_2);
  }
  lVar4 = param_1[0x5f];
  *param_3 = lVar4;
  return CONCAT71((int7)((ulonglong)lVar4 >> 8),1);
}


