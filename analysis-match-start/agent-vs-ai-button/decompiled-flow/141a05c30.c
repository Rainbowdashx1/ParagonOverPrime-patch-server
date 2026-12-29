// Entry: 141a05c30
// Requested addresses: 141a05c30
// Status: ok

ulonglong FUN_141a05c30(undefined8 param_1)

{
  undefined **ppuVar1;
  char cVar2;
  byte bVar3;
  undefined4 uVar4;
  int iVar5;
  int iVar6;
  ulonglong uVar7;
  undefined8 uVar8;
  longlong lVar9;
  longlong *plVar10;
  undefined8 *puVar11;
  undefined *puVar12;
  byte bVar13;
  longlong *plVar14;
  undefined8 uStackX_18;
  undefined **ppuStackX_20;
  undefined *puStack_128;
  ulonglong uStack_120;
  longlong alStack_118 [8];
  int iStack_d4;
  undefined2 uStack_cb;
  undefined1 uStack_c9;
  longlong lStack_c8;
  undefined8 uStack_c0;
  longlong lStack_b8;
  undefined8 uStack_b0;
  longlong lStack_a8;
  undefined8 uStack_a0;
  longlong lStack_98;
  ulonglong uStack_90;
  undefined1 auStack_88 [8];
  int iStack_80;
  longlong lStack_60;
  longlong lStack_50;
  
  uStackX_18 = (undefined **)((ulonglong)uStackX_18 & 0xffffffff00000000);
  uVar7 = func_0x0001414a7540();
  if (*(longlong *)(uVar7 + 0x6a0) == 0) {
    return uVar7 & 0xffffffffffffff00;
  }
  uVar8 = func_0x00014153d070(param_1);
  func_0x000140b1c200(uVar8);
  uVar8 = func_0x000141736e80(param_1);
  FUN_141735c10(uVar8,&lStack_98);
  lVar9 = lStack_98;
  iVar6 = (int)uStack_90;
  if (iVar6 < 2) {
    bVar13 = 0;
    goto LAB_141a06185;
  }
  uStackX_18 = &puStack_128;
  ppuStackX_20 = &puStack_128;
  puStack_128 = (undefined *)0x0;
  uStack_120 = CONCAT44(uStack_120._4_4_,iVar6);
  if (iVar6 == 0) {
    uStack_120 = uStack_90 & 0xffffffff;
  }
  else {
    FUN_1408132f0(&puStack_128,uStack_90 & 0xffffffff,0);
    func_0x0001443f7454(puStack_128,lVar9,(longlong)iVar6 * 2);
  }
  uVar8 = FUN_1414e04a0(param_1);
  uVar4 = FUN_1414e24a0(uVar8,&puStack_128);
  uVar8 = FUN_1414e04a0(param_1);
  FUN_1414e0af0(uVar8,auStack_88,uVar4);
  alStack_118[0] = 0;
  alStack_118[1] = 0;
  alStack_118[2] = 0;
  alStack_118[3] = 0;
  alStack_118[4] = 0;
  alStack_118[5] = 0;
  alStack_118[6] = 0;
  alStack_118[7] = 0;
  uStack_cb = 0;
  uStack_c9 = 0;
  lStack_c8 = 0;
  uStack_c0 = 0;
  lStack_b8 = 0;
  uStack_b0 = 0;
  lStack_a8 = 0;
  uStack_a0 = 0;
  FUN_1414f72d0(alStack_118);
  cVar2 = FUN_141a0b410(param_1,alStack_118);
  iVar6 = 0;
  if (cVar2 != '\0') {
    iVar6 = iStack_d4;
  }
  uVar8 = func_0x0001414e1470(param_1);
  cVar2 = FUN_1414ee360(uVar8);
  if ((iStack_80 == 0) || (iVar6 == 0)) {
    if (cVar2 != '\0') {
      puVar12 = &UNK_144bea020;
      goto LAB_141a060dd;
    }
  }
  else {
    puStack_128 = (undefined *)0x0;
    uStack_120 = 0;
    uStackX_18 = (undefined **)CONCAT44(uStackX_18._4_4_,1);
    FUN_141c42ea0(&puStack_128,iStack_80);
    puVar12 = &DAT_1444f7a80;
    if ((int)uStack_120 != 0) {
      puVar12 = puStack_128;
    }
    FUN_141d7e0a0(&ppuStackX_20,puVar12,1);
    if (puStack_128 != (undefined *)0x0) {
      FUN_141ca4720();
    }
    ppuVar1 = ppuStackX_20;
    lVar9 = func_0x0001414a7540(param_1);
    plVar10 = *(longlong **)(lVar9 + 0x6a0);
    if ((plVar10[5] != 0) && (lVar9 = FUN_141b3b940(), lVar9 != 0)) {
      if ((*(int *)(lVar9 + 0x38) <= *(int *)(plVar10[5] + 0x38)) &&
         ((*(longlong *)(*(longlong *)(plVar10[5] + 0x30) + (longlong)*(int *)(lVar9 + 0x38) * 8) ==
           lVar9 + 0x30 && (ppuVar1 != (undefined **)0x0)))) {
        uStackX_18 = ppuVar1;
        plVar10 = (longlong *)(**(code **)(*plVar10 + 0x288))(plVar10);
        if ((int)plVar10[1] != *(int *)((longlong)plVar10 + 0x34)) {
          iVar5 = func_0x000141d85800((ulonglong)ppuVar1 & 0xffffffff);
          plVar14 = plVar10 + 7;
          if ((longlong *)plVar10[8] != (longlong *)0x0) {
            plVar14 = (longlong *)plVar10[8];
          }
          iVar5 = *(int *)((longlong)plVar14 +
                          ((longlong)(int)plVar10[9] - 1U & (longlong)(iVar5 + uStackX_18._4_4_)) *
                          4);
          if (iVar5 != -1) {
            do {
              plVar14 = (longlong *)(*plVar10 + (longlong)iVar5 * 0x18);
              if ((undefined **)*plVar14 == ppuVar1) {
                plVar10 = plVar14 + 1;
                if (plVar14 == (longlong *)0x0) {
                  plVar10 = (longlong *)0x0;
                }
                if ((plVar10 != (longlong *)0x0) && (lVar9 = *plVar10, lVar9 != 0)) {
                  if ((*(int *)(lVar9 + 0xc) < 0) || (*(int *)(lVar9 + 0x10) < 0))
                  goto LAB_141a060c3;
                  if ((iVar6 < *(int *)(lVar9 + 0xc)) || (*(int *)(lVar9 + 0x10) < iVar6)) {
                    bVar13 = 0;
                  }
                  else {
                    bVar13 = 1;
                  }
                  puStack_128 = (undefined *)0x0;
                  uStack_120 = 0;
                  uStackX_18 = (undefined **)CONCAT44(uStackX_18._4_4_,2);
                  FUN_141c42ea0(&puStack_128,iVar6);
                  puVar12 = &DAT_1444f7a80;
                  if ((int)uStack_120 != 0) {
                    puVar12 = puStack_128;
                  }
                  FUN_141d7e0a0(&ppuStackX_20,puVar12,1);
                  if (puStack_128 != (undefined *)0x0) {
                    FUN_141ca4720();
                  }
                  ppuVar1 = ppuStackX_20;
                  lVar9 = func_0x0001414a7540(param_1);
                  plVar10 = *(longlong **)(lVar9 + 0x6a0);
                  if ((plVar10[5] == 0) || (lVar9 = FUN_141b3b940(), lVar9 == 0))
                  goto LAB_141a06038;
                  if ((*(int *)(plVar10[5] + 0x38) < *(int *)(lVar9 + 0x38)) ||
                     ((*(longlong *)
                        (*(longlong *)(plVar10[5] + 0x30) + (longlong)*(int *)(lVar9 + 0x38) * 8) !=
                       lVar9 + 0x30 || (ppuVar1 == (undefined **)0x0)))) goto LAB_141a06038;
                  uStackX_18 = ppuVar1;
                  plVar10 = (longlong *)(**(code **)(*plVar10 + 0x288))(plVar10);
                  if ((int)plVar10[1] == *(int *)((longlong)plVar10 + 0x34)) goto LAB_141a06038;
                  iVar6 = func_0x000141d85800((ulonglong)ppuVar1 & 0xffffffff);
                  plVar14 = plVar10 + 7;
                  if ((longlong *)plVar10[8] != (longlong *)0x0) {
                    plVar14 = (longlong *)plVar10[8];
                  }
                  iVar6 = *(int *)((longlong)plVar14 +
                                  ((longlong)(int)plVar10[9] - 1U &
                                  (longlong)(iVar6 + uStackX_18._4_4_)) * 4);
                  if (iVar6 == -1) goto LAB_141a06038;
                  goto LAB_141a06020;
                }
                break;
              }
              iVar5 = (int)plVar14[2];
            } while (iVar5 != -1);
          }
        }
      }
    }
  }
  goto LAB_141a060f7;
LAB_141a060c3:
  if (cVar2 != '\0') {
    puVar12 = &UNK_144bea038;
LAB_141a060dd:
    puVar11 = (undefined8 *)FUN_141d7df70(&uStackX_18,puVar12,1);
    uVar8 = *puVar11;
    goto LAB_141a060ef;
  }
  goto LAB_141a060f7;
  while (iVar6 = (int)plVar14[2], iVar6 != -1) {
LAB_141a06020:
    plVar14 = (longlong *)(*plVar10 + (longlong)iVar6 * 0x18);
    if ((undefined **)*plVar14 == ppuVar1) {
      plVar10 = plVar14 + 1;
      if (plVar14 == (longlong *)0x0) {
        plVar10 = (longlong *)0x0;
      }
      if ((plVar10 != (longlong *)0x0) && (lVar9 = *plVar10, lVar9 != 0)) {
        if ((*(int *)(lVar9 + 0xc) < 0) || (*(int *)(lVar9 + 0x10) < 0)) goto LAB_141a060c3;
        if ((iStack_80 < *(int *)(lVar9 + 0xc)) || (*(int *)(lVar9 + 0x10) < iStack_80)) {
          bVar3 = 0;
        }
        else {
          bVar3 = 1;
        }
        bVar13 = bVar13 & bVar3;
        if (bVar13 == 0) {
          if (cVar2 != '\0') {
            puVar11 = (undefined8 *)FUN_141d7df70(&uStackX_18,&UNK_144bea038,1);
            FUN_141a082b0(param_1,*puVar11);
          }
        }
        else {
          uStackX_18 = (undefined **)0x0;
          FUN_141a082b0(param_1,0);
        }
        goto LAB_141a060fa;
      }
      break;
    }
  }
LAB_141a06038:
  uStackX_18 = (undefined **)0x0;
  uVar8 = 0;
LAB_141a060ef:
  FUN_141a082b0(param_1,uVar8);
LAB_141a060f7:
  bVar13 = 0;
LAB_141a060fa:
  if (lStack_a8 != 0) {
    FUN_141ca4720();
  }
  if (lStack_b8 != 0) {
    FUN_141ca4720();
  }
  if (lStack_c8 != 0) {
    FUN_141ca4720();
  }
  if (alStack_118[6] != 0) {
    FUN_141ca4720();
  }
  if (alStack_118[4] != 0) {
    FUN_141ca4720();
  }
  if (alStack_118[2] != 0) {
    FUN_141ca4720();
  }
  if (alStack_118[0] != 0) {
    FUN_141ca4720();
  }
  if (lStack_50 != 0) {
    FUN_141ca4720();
  }
  if (lStack_60 != 0) {
    FUN_141ca4720();
  }
LAB_141a06185:
  if (lStack_98 != 0) {
    FUN_141ca4720();
  }
  return (ulonglong)bVar13;
}


