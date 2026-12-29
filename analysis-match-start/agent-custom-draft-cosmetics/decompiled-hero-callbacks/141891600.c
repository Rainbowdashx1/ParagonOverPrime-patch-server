// Function: FUN_141891600
// Entry: 141891600
// Status: ok

void FUN_141891600(longlong param_1)

{
  longlong *plVar1;
  short sVar2;
  short sVar3;
  int iVar4;
  longlong lVar5;
  longlong *plVar6;
  char cVar7;
  uint uVar8;
  longlong *plVar9;
  longlong lVar10;
  longlong *plVar11;
  short *psVar12;
  undefined8 *puVar13;
  undefined8 uVar14;
  uint uVar15;
  longlong lVar16;
  longlong *plVar17;
  undefined8 *puVar18;
  longlong lVar19;
  int iVar20;
  longlong *plVar21;
  longlong *plVar22;
  bool bVar23;
  undefined1 auStack_a8 [8];
  undefined1 auStack_a0 [8];
  undefined1 auStack_98 [16];
  longlong alStack_88 [2];
  undefined1 uStack_78;
  longlong *plStack_70;
  undefined8 uStack_68;
  
  plVar9 = (longlong *)FUN_141a59240(param_1,0);
  lVar10 = FUN_1416744e0(param_1);
  if (lVar10 != 0) {
    iVar20 = *(int *)(lVar10 + 0xc);
    if (iVar20 < iRam00000001461958d4) {
      uVar15 = iVar20 >> 0x1f & 0xffff;
      uVar8 = iVar20 + uVar15;
      lVar19 = *(longlong *)(lRam00000001461958c0 + (longlong)((int)uVar8 >> 0x10) * 8) +
               (longlong)(int)((uVar8 & 0xffff) - uVar15) * 0x18;
    }
    else {
      lVar19 = 0;
    }
    if ((((*(uint *)(lVar19 + 8) >> 0x1d & 1) == 0) && (cVar7 = FUN_14168afc0(), cVar7 != '\0')) &&
       (plVar9 != (longlong *)0x0)) {
      iVar20 = *(int *)((longlong)plVar9 + 0xc);
      if (iVar20 < iRam00000001461958d4) {
        uVar15 = iVar20 >> 0x1f & 0xffff;
        uVar8 = iVar20 + uVar15;
        lVar19 = *(longlong *)(lRam00000001461958c0 + (longlong)((int)uVar8 >> 0x10) * 8) +
                 (longlong)(int)((uVar8 & 0xffff) - uVar15) * 0x18;
      }
      else {
        lVar19 = 0;
      }
      if ((*(uint *)(lVar19 + 8) >> 0x1d & 1) == 0) {
        plVar21 = *(longlong **)(param_1 + 0x500);
        plVar1 = plVar21 + *(int *)(param_1 + 0x508);
        lVar19 = lRam00000001461958c0;
        iVar20 = iRam00000001461958d4;
        if (plVar21 != plVar1) {
code_r0x000141891710:
          lVar5 = *plVar21;
          plVar6 = *(longlong **)(lVar5 + 0x2c8);
          if (plVar6 == (longlong *)0x0) {
code_r0x00014189175f:
            bVar23 = false;
          }
          else {
            iVar4 = *(int *)((longlong)plVar6 + 0xc);
            if (iVar4 < iVar20) {
              uVar15 = iVar4 >> 0x1f & 0xffff;
              uVar8 = iVar4 + uVar15;
              lVar16 = *(longlong *)(lVar19 + (longlong)((int)uVar8 >> 0x10) * 8) +
                       (longlong)(int)((uVar8 & 0xffff) - uVar15) * 0x18;
            }
            else {
              lVar16 = 0;
            }
            if ((*(uint *)(lVar16 + 8) >> 0x1d & 1) != 0) goto code_r0x00014189175f;
            bVar23 = true;
          }
          if (!bVar23) goto code_r0x0001418918d8;
          if (plVar6 != plVar9) {
            plVar22 = (longlong *)0x0;
            plStack_70 = (longlong *)0x0;
            uStack_68 = 0;
            alStack_88[0] = 0;
            alStack_88[1] = 0;
            uStack_78 = 0;
            plVar11 = (longlong *)(**(code **)(*plVar6 + 0x690))(plVar6,auStack_98);
            puVar18 = *(undefined8 **)(lVar10 + 0x2f0);
            puVar13 = puVar18 + (longlong)*(int *)(lVar10 + 0x2f8) * 5;
            if (puVar18 != puVar13) {
              do {
                iVar20 = *(int *)(puVar18 + 1);
                if (iVar20 == (int)plVar11[1]) {
                  if (1 < iVar20) {
                    psVar12 = (short *)*puVar18;
                    lVar19 = *plVar11 - (longlong)psVar12;
                    do {
                      sVar2 = *psVar12;
                      sVar3 = *(short *)((longlong)psVar12 + lVar19);
                      if (sVar2 != sVar3) break;
                      psVar12 = psVar12 + 1;
                    } while (sVar3 != 0);
                    bVar23 = sVar2 == sVar3;
                    goto code_r0x000141891888;
                  }
code_r0x000141891903:
                  FUN_140b8a880(alStack_88,puVar18);
                  uStack_78 = *(undefined1 *)(puVar18 + 2);
                  FUN_140825b80(&plStack_70,puVar18 + 3);
                  if (*plVar11 != 0) {
                    FUN_141ca4720();
                  }
                  plVar11 = (longlong *)func_0x00014178f2a0(plVar9,auStack_a8);
                  plVar22 = plStack_70;
                  if (plStack_70 == plStack_70 + (int)uStack_68) goto code_r0x00014189196e;
                  plVar17 = plStack_70;
                  goto code_r0x000141891960;
                }
                bVar23 = iVar20 + (int)plVar11[1] == 1;
code_r0x000141891888:
                if (bVar23) goto code_r0x000141891903;
                puVar18 = puVar18 + 5;
              } while (puVar18 != puVar13);
            }
            lVar19 = 0;
            if (*plVar11 != 0) {
              FUN_141ca4720();
            }
            goto code_r0x0001418918a6;
          }
          plVar6 = *(longlong **)(lVar5 + 0x780);
          if (plVar6 != (longlong *)0x0) {
            uVar8 = *(uint *)((longlong)plVar6 + 0xc);
            if ((int)uVar8 < iVar20) {
              uVar15 = uVar8 & 0xffff;
              if ((int)uVar8 < 0) {
                uVar8 = uVar8 + 0xffff;
                uVar15 = uVar15 - 0x10000;
              }
              lVar16 = *(longlong *)(lVar19 + (longlong)((int)uVar8 >> 0x10) * 8) +
                       (longlong)(int)uVar15 * 0x18;
            }
            else {
              lVar16 = 0;
            }
            if (((*(uint *)(lVar16 + 8) >> 0x1d & 1) != 0) || (*(char *)(lVar5 + 0x7a8) != '\0'))
            goto code_r0x0001418918d8;
            (**(code **)(*plVar6 + 0x280))(plVar6,CONCAT71((int7)((ulonglong)lVar16 >> 8),1));
            goto code_r0x0001418918ca;
          }
          goto code_r0x0001418918d8;
        }
      }
    }
  }
  return;
  while (plVar17 = plVar17 + 1, plVar17 != plStack_70 + (int)uStack_68) {
code_r0x000141891960:
    if (*plVar17 == *plVar11) {
      puVar13 = (undefined8 *)func_0x00014178f2a0(plVar6,auStack_a0);
      uVar14 = func_0x0001414ddc50(param_1);
      cVar7 = FUN_1414ec750(uVar14,*puVar13,1);
      if (cVar7 != '\0') {
        func_0x000141876010(lVar5,1);
        lVar19 = alStack_88[0];
        goto code_r0x0001418918a6;
      }
      break;
    }
  }
code_r0x00014189196e:
  func_0x000141876010(lVar5,0);
  lVar19 = alStack_88[0];
code_r0x0001418918a6:
  if (plVar22 != (longlong *)0x0) {
    FUN_141ca4720(plVar22);
  }
  if (lVar19 != 0) {
    FUN_141ca4720(lVar19);
  }
code_r0x0001418918ca:
  lVar19 = lRam00000001461958c0;
  iVar20 = iRam00000001461958d4;
code_r0x0001418918d8:
  plVar21 = plVar21 + 1;
  if (plVar21 == plVar1) {
    return;
  }
  goto code_r0x000141891710;
}


