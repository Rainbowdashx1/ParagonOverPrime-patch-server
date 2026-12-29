// Requested: 141616870
// Entry: 141616870
// End: 141616a14
// Status: ok

undefined8
FUN_141616870(undefined8 param_1,undefined4 param_2,undefined4 param_3,undefined1 param_4,
             longlong *param_5,longlong *param_6)

{
  int iVar1;
  longlong lVar2;
  char cVar3;
  undefined8 uVar4;
  undefined *puVar5;
  longlong lVar6;
  undefined8 uStack_60;
  undefined **ppuStack_58;
  undefined8 uStack_50;
  int iStack_48;
  undefined4 uStack_44;
  undefined *puStack_40;
  undefined8 uStack_38;
  
  puStack_40 = (undefined *)0x0;
  uStack_38 = 0;
  FUN_141c42ea0(&puStack_40,param_3);
  puVar5 = &DAT_1444f7a80;
  if ((int)uStack_38 != 0) {
    puVar5 = puStack_40;
  }
  FUN_141d7e0a0(&uStack_60,puVar5,1);
  if (puStack_40 != (undefined *)0x0) {
    FUN_141ca4720();
  }
  uVar4 = func_0x0001414dc730(param_1);
  cVar3 = FUN_1414edd90(uVar4,uStack_60);
  if (cVar3 == '\0') {
    uStack_60 = 0;
  }
  ppuStack_58 = (undefined **)&uStack_50;
  uStack_50 = 0;
  iStack_48 = (int)param_6[1];
  lVar6 = (longlong)iStack_48;
  lVar2 = *param_6;
  if (iStack_48 == 0) {
    uStack_44 = 0;
  }
  else {
    FUN_1408132f0(&uStack_50,iStack_48,0);
    func_0x0001443f7454(uStack_50,lVar2,lVar6 * 2);
  }
  ppuStack_58 = &puStack_40;
  puStack_40 = (undefined *)0x0;
  iVar1 = (int)param_5[1];
  lVar2 = *param_5;
  uStack_38 = CONCAT44(uStack_38._4_4_,iVar1);
  if (iVar1 == 0) {
    uStack_38 = 0;
  }
  else {
    FUN_1408132f0(&puStack_40,iVar1,0);
    func_0x0001443f7454(puStack_40,lVar2,(longlong)iVar1 * 2);
  }
  uVar4 = FUN_1416162f0(param_1,param_2,uStack_60,param_4,&puStack_40,&uStack_50,0,0,0);
  if (*param_5 != 0) {
    FUN_141ca4720();
  }
  if (*param_6 != 0) {
    FUN_141ca4720();
  }
  return uVar4;
}

