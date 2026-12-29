// Function: FUN_141884780
// Entry: 141884780
// Status: ok

void FUN_141884780(longlong param_1)

{
  int iVar1;
  longlong *plVar2;
  uint uVar3;
  longlong lVar4;
  longlong lVar5;
  longlong lVar6;
  uint uVar7;
  undefined8 uStackX_8;
  code *pcStack_18;
  undefined4 uStack_10;
  
  func_0x000141596740();
  plVar2 = *(longlong **)(param_1 + 0x2b0);
  if (plVar2 != (longlong *)0x0) {
    iVar1 = *(int *)((longlong)plVar2 + 0xc);
    if (iVar1 < iRam00000001461958d4) {
      uVar7 = iVar1 >> 0x1f & 0xffff;
      uVar3 = iVar1 + uVar7;
      lVar4 = *(longlong *)(lRam00000001461958c0 + (longlong)((int)uVar3 >> 0x10) * 8) +
              (longlong)(int)((uVar3 & 0xffff) - uVar7) * 0x18;
    }
    else {
      lVar4 = 0;
    }
    if ((*(uint *)(lVar4 + 8) >> 0x1d & 1) == 0) {
      (**(code **)(*plVar2 + 0x2d0))(plVar2);
    }
  }
  uStackX_8 = 0;
  *(undefined8 *)(param_1 + 0x2b8) = 0;
  pcStack_18 = FUN_14188ad20;
  uStack_10 = 0;
  lVar5 = func_0x0001443f746c(&UNK_144bd4bc0,&UNK_14457b294);
  lVar4 = 0;
  while (lVar5 != 0) {
    lVar6 = func_0x0001443f746c(lVar5 + 2,&UNK_14457b294);
    lVar4 = lVar5;
    lVar5 = lVar6;
  }
  FUN_141d7e0a0(&uStackX_8,lVar4 + 4,1);
  FUN_14156f560(*(longlong *)(param_1 + 0x298) + 0x270,param_1,&pcStack_18,uStackX_8);
  pcStack_18 = FUN_14188ae40;
  uStack_10 = 0;
  lVar5 = func_0x0001443f746c(&UNK_144bd4c20,&UNK_14457b294);
  lVar4 = 0;
  while (lVar6 = lVar5, lVar6 != 0) {
    lVar5 = func_0x0001443f746c(lVar6 + 2,&UNK_14457b294);
    lVar4 = lVar6;
  }
  FUN_141d7e0a0(&uStackX_8,lVar4 + 4,1);
  FUN_14156f560(*(longlong *)(param_1 + 0x2a0) + 0x270,param_1,&pcStack_18,uStackX_8);
  return;
}


