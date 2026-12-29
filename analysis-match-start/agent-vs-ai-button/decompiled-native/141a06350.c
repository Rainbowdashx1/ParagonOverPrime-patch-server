// Entry: 141a06350
// Requested addresses: 141a06350
// Status: ok

/* WARNING: Removing unreachable block (ram,0x000141a06440) */
/* WARNING: Removing unreachable block (ram,0x000141a06450) */
/* WARNING: Removing unreachable block (ram,0x000141a06466) */

byte FUN_141a06350(longlong param_1,byte *param_2,undefined1 *param_3)

{
  longlong *plVar1;
  char cVar2;
  char cVar3;
  byte bVar4;
  byte bVar5;
  undefined1 uVar6;
  longlong lVar7;
  undefined8 uVar8;
  undefined8 *puVar9;
  undefined8 uStackX_10;
  
  lVar7 = FUN_1419f9b10();
  if (lVar7 == 0) {
    return *param_2;
  }
  cVar2 = *(char *)(lVar7 + 0x301);
  if (cVar2 == '\f') {
LAB_141a063a6:
    bVar4 = *param_2;
  }
  else {
    if (cVar2 != '\r') {
      lVar7 = func_0x00014153d070();
      *param_2 = *param_2 & *(int *)(lVar7 + 0x268) < 1;
      goto LAB_141a063a6;
    }
    lVar7 = FUN_1414df2a0(param_1);
    bVar4 = *param_2 & *(char *)(lVar7 + 0x4e) == '\0';
  }
  if ((cVar2 == '\x02') || ((byte)(cVar2 - 0xbU) < 3)) {
    bVar5 = 0;
    if (cVar2 != '\n') {
      bVar5 = cVar2 != '\x01' & bVar4;
    }
    *param_2 = bVar5;
    if (cVar2 == '\v') {
      lVar7 = func_0x000141445db0(param_1);
      *param_2 = *param_2 & 1 < *(int *)(lVar7 + 0x88);
    }
  }
  else {
    *param_2 = 0;
  }
  uStackX_10 = 0;
  *param_3 = cVar2 != '\x02';
  plVar1 = (longlong *)(param_1 + 0x2c0);
  func_0x0001415b0450(*plVar1,0);
  lVar7 = func_0x0001414e1470(param_1);
  if (*(longlong *)(lVar7 + 0x28) == -1) {
    return *param_2;
  }
  uVar8 = func_0x0001414e1470(param_1);
  cVar3 = FUN_1414ee360(uVar8);
  if (cVar2 == '\x01') {
    *param_2 = 0;
LAB_141a064bf:
    if (cVar3 != '\0') {
      uVar6 = *param_3;
      goto LAB_141a065a2;
    }
  }
  else {
    if (cVar2 != '\x02') goto LAB_141a064bf;
    lVar7 = FUN_1414df2a0(param_1);
    cVar2 = *(char *)(lVar7 + 0x4b);
    if (cVar3 != '\0') {
      uVar8 = FUN_1414e04a0();
      cVar3 = FUN_1414ee2e0(uVar8);
      *param_2 = *param_2 & cVar3 == '\0';
      lVar7 = func_0x0001414e1470(param_1);
      bVar4 = func_0x0001414ed100(lVar7 + 0x28);
      if (bVar4 == 0) {
        puVar9 = (undefined8 *)FUN_141d7df70(&uStackX_10,&UNK_144bea008,1);
        FUN_141a082b0(param_1,*puVar9);
      }
      if (cVar2 == '\x0f') {
        bVar5 = FUN_141a05c30(param_1,param_2);
        bVar4 = bVar4 & bVar5;
      }
      uVar8 = 3;
      if (bVar4 != 0) {
        uVar8 = 0;
      }
      FUN_1415afe00(*plVar1,uVar8);
      FUN_141b14180(*plVar1,bVar4 ^ 1);
      *(byte *)(*plVar1 + 0x301) = bVar4;
      uVar6 = *param_3;
      goto LAB_141a065a2;
    }
    uVar8 = func_0x0001414e1470(param_1);
    lVar7 = FUN_1414e0a30(uVar8);
    if ((lVar7 != 0) && (*(char *)(lVar7 + 0x4d) != '\0')) {
      *param_2 = 0;
    }
  }
  uVar6 = 1;
LAB_141a065a2:
  *param_3 = uVar6;
  return *param_2;
}


