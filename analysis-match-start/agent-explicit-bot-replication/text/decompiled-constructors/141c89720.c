// Requested: 141c89720
// Entry: 141c89720
// End: 141c89728
// Status: ok

/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */

undefined8 * FUN_141c89720(undefined8 *param_1,undefined8 *param_2)

{
  int iVar1;
  undefined8 *puVar2;
  undefined8 *puVar3;
  undefined8 uVar4;
  undefined8 uVar5;
  bool bVar6;
  longlong lVar7;
  longlong lVar8;
  longlong lStack_48;
  int iStack_40;
  undefined4 uStack_3c;
  longlong lStack_38;
  
  bVar6 = false;
  puVar2 = (undefined8 *)func_0x000141a00890(0x70);
  if (puVar2 == (undefined8 *)0x0) {
    puVar2 = (undefined8 *)0x0;
    lVar8 = lStack_48;
  }
  else {
    uVar4 = *param_2;
    lVar8 = 0;
    iStack_40 = *(int *)(param_2 + 1);
    lVar7 = (longlong)iStack_40;
    lStack_48 = 0;
    if (iStack_40 == 0) {
      uStack_3c = 0;
    }
    else {
      FUN_1408132f0(&lStack_48,iStack_40,0);
      lVar8 = lStack_48;
      func_0x0001443f7454(lStack_48,uVar4,lVar7 * 2);
    }
    iVar1 = iStack_40;
    *puVar2 = &UNK_144ef28c0;
    puVar2[1] = 0;
    puVar2[2] = 0;
    FUN_141cc69c0(puVar2 + 3);
    puVar2[3] = &UNK_144ef1e30;
    puVar2[5] = 0;
    puVar2[6] = 0;
    *puVar2 = &UNK_144ef2960;
    puVar2[7] = lVar8;
    *(int *)(puVar2 + 8) = iVar1;
    *(undefined4 *)((longlong)puVar2 + 0x44) = uStack_3c;
    InitializeCriticalSection(puVar2 + 9);
    SetCriticalSectionSpinCount(puVar2 + 9,4000);
    bVar6 = true;
    lVar8 = 0;
  }
  *param_1 = puVar2;
  puVar3 = (undefined8 *)func_0x000141a00890(0x18);
  if (puVar3 == (undefined8 *)0x0) {
    puVar3 = (undefined8 *)0x0;
  }
  else {
    *(undefined4 *)(puVar3 + 1) = 1;
    *puVar3 = &UNK_1444fa1f8;
    *(undefined4 *)((longlong)puVar3 + 0xc) = 1;
    puVar3[2] = puVar2;
  }
  param_1[1] = puVar3;
  func_0x0001408097a0(param_1,puVar2,puVar2);
  if ((bVar6) && (lVar8 != 0)) {
    if (_DAT_1461119e0 == (longlong *)0x0) {
      FUN_141ca50d0();
    }
    (**(code **)(*_DAT_1461119e0 + 0x30))(_DAT_1461119e0,lVar8);
  }
  *(undefined4 *)(param_1 + 2) = 0;
  uVar4 = FUN_141cc72f0(&lStack_48,param_2);
  uVar5 = (**(code **)(*(longlong *)*param_1 + 0x30))();
  FUN_141cc8c00(uVar5,uVar4);
  if (lStack_38 != 0) {
    if (_DAT_1461119e0 == (longlong *)0x0) {
      FUN_141ca50d0();
    }
    (**(code **)(*_DAT_1461119e0 + 0x30))(_DAT_1461119e0,lStack_38);
  }
  return param_1;
}

