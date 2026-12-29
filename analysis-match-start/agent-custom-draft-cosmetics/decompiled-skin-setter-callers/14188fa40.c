// Function: FUN_14188fa40
// Entry: 14188fa40
// Status: ok

void FUN_14188fa40(longlong param_1,longlong *param_2,longlong *param_3,char param_4)

{
  longlong *plVar1;
  int *piVar2;
  short sVar3;
  short sVar4;
  int iVar5;
  char cVar6;
  uint uVar7;
  longlong *plVar8;
  longlong lVar9;
  longlong lVar10;
  undefined8 uVar11;
  longlong lVar12;
  undefined8 *puVar13;
  longlong *plVar14;
  short *psVar15;
  uint uVar16;
  longlong *plVar17;
  undefined8 *puVar18;
  longlong *plVar19;
  longlong lVar20;
  int iVar21;
  longlong *plVar22;
  longlong *plVar23;
  bool bVar24;
  undefined8 uStack_a8;
  longlong *plStack_a0;
  undefined4 auStack_98 [2];
  undefined1 auStack_90 [8];
  longlong *plStack_88;
  undefined8 uStack_80;
  undefined1 auStack_78 [8];
  longlong *plStack_70;
  undefined8 uStack_68;
  undefined8 uStack_60;
  longlong *plStack_58;
  undefined4 uStack_50;
  longlong alStack_48 [2];
  undefined1 auStack_38 [16];
  
  plVar8 = (longlong *)FUN_141b237f0();
  lVar12 = plVar8[0x23];
  if (lVar12 == 0) {
    (**(code **)(*plVar8 + 0x3a0))(plVar8);
    lVar12 = plVar8[0x23];
    if (lVar12 == 0) goto code_r0x00014188fd41;
  }
  iVar21 = *(int *)(lVar12 + 0xc);
  lVar20 = 0;
  if (iVar21 < iRam00000001461958d4) {
    uVar16 = iVar21 >> 0x1f & 0xffff;
    uVar7 = iVar21 + uVar16;
    lVar9 = *(longlong *)(lRam00000001461958c0 + (longlong)((int)uVar7 >> 0x10) * 8) +
            (longlong)(int)((uVar7 & 0xffff) - uVar16) * 0x18;
  }
  else {
    lVar9 = 0;
  }
  if (((*(uint *)(lVar9 + 8) >> 0x1d & 1) == 0) && (lVar9 = FUN_14361e4a0(param_1,0), lVar9 != 0)) {
    lVar10 = FUN_141adcbd0();
    if ((*(int *)(lVar10 + 0x38) <= *(int *)(*(longlong *)(lVar9 + 0x10) + 0x38)) &&
       (*(longlong *)
         (*(longlong *)(*(longlong *)(lVar9 + 0x10) + 0x30) + (longlong)*(int *)(lVar10 + 0x38) * 8)
        == lVar10 + 0x30)) {
      iVar21 = *(int *)(lVar9 + 0xc);
      if (iVar21 < iRam00000001461958d4) {
        uVar16 = iVar21 >> 0x1f & 0xffff;
        uVar7 = iVar21 + uVar16;
        lVar10 = *(longlong *)(lRam00000001461958c0 + (longlong)((int)uVar7 >> 0x10) * 8) +
                 (longlong)(int)((uVar7 & 0xffff) - uVar16) * 0x18;
      }
      else {
        lVar10 = 0;
      }
      if ((*(uint *)(lVar10 + 8) >> 0x1d & 1) == 0) {
        if (*(longlong **)(lVar9 + 0x228) == param_2) {
          if (param_4 == '\0') {
            uVar11 = (**(code **)(*param_3 + 0x690))(param_3,alStack_48);
            FUN_141a48e20(&uStack_60,param_1,uVar11);
            if (alStack_48[0] != 0) {
              FUN_141ca4720();
            }
            uStack_a8 = uStack_60;
            plStack_a0 = plStack_58;
            if (plStack_58 != (longlong *)0x0) {
              LOCK();
              *(int *)(plStack_58 + 1) = (int)plStack_58[1] + 1;
              UNLOCK();
            }
            auStack_98[0] = uStack_50;
            uVar11 = FUN_141cc5630(auStack_38,lVar12 + 0x340);
            FUN_1414cbe00(auStack_78,uVar11,&uStack_a8);
            plStack_88 = plStack_70;
            if (plStack_70 != (longlong *)0x0) {
              LOCK();
              *(int *)(plStack_70 + 1) = (int)plStack_70[1] + 1;
              UNLOCK();
            }
            uStack_80 = CONCAT44(uStack_80._4_4_,(int)uStack_68);
            uVar11 = FUN_14157d880(param_1,auStack_90,0,0,0,auStack_90);
            plVar8 = plStack_70;
            *(undefined8 *)(param_1 + 0x658) = uVar11;
            if (plStack_70 != (longlong *)0x0) {
              LOCK();
              plVar1 = plStack_70 + 1;
              lVar12 = *plVar1;
              *(int *)plVar1 = (int)*plVar1 + -1;
              UNLOCK();
              if ((int)lVar12 == 1) {
                (**(code **)*plStack_70)(plStack_70);
                LOCK();
                piVar2 = (int *)((longlong)plVar8 + 0xc);
                iVar21 = *piVar2;
                *piVar2 = *piVar2 + -1;
                UNLOCK();
                if (iVar21 == 1) {
                  (**(code **)(*plVar8 + 8))(plVar8,1);
                }
              }
            }
            if (plStack_58 != (longlong *)0x0) {
              LOCK();
              plVar8 = plStack_58 + 1;
              lVar12 = *plVar8;
              *(int *)plVar8 = (int)*plVar8 + -1;
              UNLOCK();
              if ((int)lVar12 == 1) {
                (**(code **)*plStack_58)(plStack_58);
                LOCK();
                piVar2 = (int *)((longlong)plStack_58 + 0xc);
                iVar21 = *piVar2;
                *piVar2 = *piVar2 + -1;
                UNLOCK();
                if (iVar21 == 1) {
                  (**(code **)(*plStack_58 + 8))(plStack_58,1);
                }
              }
            }
          }
          *(undefined1 *)(lVar9 + 0x95c) = 0;
        }
        if ((param_4 != '\0') &&
           (((*(longlong **)(lVar9 + 0x228) == param_2 || (*(longlong **)(lVar9 + 0x228) == param_3)
             ) && (lVar12 = FUN_141750480(lVar9), lVar12 != 0)))) {
          iVar21 = *(int *)(lVar12 + 0xc);
          if (iVar21 < iRam00000001461958d4) {
            uVar16 = iVar21 >> 0x1f & 0xffff;
            uVar7 = iVar21 + uVar16;
            lVar20 = *(longlong *)(lRam00000001461958c0 + (longlong)((int)uVar7 >> 0x10) * 8) +
                     (longlong)(int)((uVar7 & 0xffff) - uVar16) * 0x18;
          }
          if ((*(uint *)(lVar20 + 8) >> 0x1d & 1) == 0) {
            puVar13 = (undefined8 *)func_0x00014178f2a0(lVar12,alStack_48);
            FUN_1418995e0(*(undefined8 *)(param_1 + 0x2b0),*puVar13);
          }
        }
      }
    }
  }
code_r0x00014188fd41:
  plVar8 = (longlong *)FUN_141a59240(param_1,0);
  lVar12 = FUN_1416744e0(param_1);
  if (lVar12 != 0) {
    iVar21 = *(int *)(lVar12 + 0xc);
    if (iVar21 < iRam00000001461958d4) {
      uVar16 = iVar21 >> 0x1f & 0xffff;
      uVar7 = iVar21 + uVar16;
      lVar20 = *(longlong *)(lRam00000001461958c0 + (longlong)((int)uVar7 >> 0x10) * 8) +
               (longlong)(int)((uVar7 & 0xffff) - uVar16) * 0x18;
    }
    else {
      lVar20 = 0;
    }
    if ((((*(uint *)(lVar20 + 8) >> 0x1d & 1) == 0) && (cVar6 = FUN_14168afc0(), cVar6 != '\0')) &&
       (plVar8 != (longlong *)0x0)) {
      iVar21 = *(int *)((longlong)plVar8 + 0xc);
      if (iVar21 < iRam00000001461958d4) {
        uVar16 = iVar21 >> 0x1f & 0xffff;
        uVar7 = iVar21 + uVar16;
        lVar20 = *(longlong *)(lRam00000001461958c0 + (longlong)((int)uVar7 >> 0x10) * 8) +
                 (longlong)(int)((uVar7 & 0xffff) - uVar16) * 0x18;
      }
      else {
        lVar20 = 0;
      }
      if ((*(uint *)(lVar20 + 8) >> 0x1d & 1) == 0) {
        plVar22 = *(longlong **)(param_1 + 0x500);
        plVar1 = plVar22 + *(int *)(param_1 + 0x508);
        lVar20 = lRam00000001461958c0;
        iVar21 = iRam00000001461958d4;
        if (plVar22 != plVar1) {
code_r0x000141891710:
          lVar9 = *plVar22;
          plVar19 = *(longlong **)(lVar9 + 0x2c8);
          if (plVar19 == (longlong *)0x0) {
code_r0x00014189175f:
            bVar24 = false;
          }
          else {
            iVar5 = *(int *)((longlong)plVar19 + 0xc);
            if (iVar5 < iVar21) {
              uVar16 = iVar5 >> 0x1f & 0xffff;
              uVar7 = iVar5 + uVar16;
              lVar10 = *(longlong *)(lVar20 + (longlong)((int)uVar7 >> 0x10) * 8) +
                       (longlong)(int)((uVar7 & 0xffff) - uVar16) * 0x18;
            }
            else {
              lVar10 = 0;
            }
            if ((*(uint *)(lVar10 + 8) >> 0x1d & 1) != 0) goto code_r0x00014189175f;
            bVar24 = true;
          }
          if (!bVar24) goto code_r0x0001418918d8;
          if (plVar19 != plVar8) {
            plVar23 = (longlong *)0x0;
            plStack_70 = (longlong *)0x0;
            uStack_68 = 0;
            plStack_88 = (longlong *)0x0;
            uStack_80 = 0;
            auStack_78[0] = 0;
            plVar14 = (longlong *)(**(code **)(*plVar19 + 0x690))(plVar19,auStack_98);
            puVar18 = *(undefined8 **)(lVar12 + 0x2f0);
            puVar13 = puVar18 + (longlong)*(int *)(lVar12 + 0x2f8) * 5;
            if (puVar18 != puVar13) {
              do {
                iVar21 = *(int *)(puVar18 + 1);
                if (iVar21 == (int)plVar14[1]) {
                  if (1 < iVar21) {
                    psVar15 = (short *)*puVar18;
                    lVar20 = *plVar14 - (longlong)psVar15;
                    do {
                      sVar3 = *psVar15;
                      sVar4 = *(short *)((longlong)psVar15 + lVar20);
                      if (sVar3 != sVar4) break;
                      psVar15 = psVar15 + 1;
                    } while (sVar4 != 0);
                    bVar24 = sVar3 == sVar4;
                    goto code_r0x000141891888;
                  }
code_r0x000141891903:
                  FUN_140b8a880(&plStack_88,puVar18);
                  auStack_78[0] = *(undefined1 *)(puVar18 + 2);
                  FUN_140825b80(&plStack_70,puVar18 + 3);
                  if (*plVar14 != 0) {
                    FUN_141ca4720();
                  }
                  plVar14 = (longlong *)func_0x00014178f2a0(plVar8,&uStack_a8);
                  plVar23 = plStack_70;
                  if (plStack_70 == plStack_70 + (int)uStack_68) goto code_r0x00014189196e;
                  plVar17 = plStack_70;
                  goto code_r0x000141891960;
                }
                bVar24 = iVar21 + (int)plVar14[1] == 1;
code_r0x000141891888:
                if (bVar24) goto code_r0x000141891903;
                puVar18 = puVar18 + 5;
              } while (puVar18 != puVar13);
            }
            plVar19 = (longlong *)0x0;
            if (*plVar14 != 0) {
              FUN_141ca4720();
            }
            goto code_r0x0001418918a6;
          }
          plVar19 = *(longlong **)(lVar9 + 0x780);
          if (plVar19 != (longlong *)0x0) {
            uVar7 = *(uint *)((longlong)plVar19 + 0xc);
            if ((int)uVar7 < iVar21) {
              uVar16 = uVar7 & 0xffff;
              if ((int)uVar7 < 0) {
                uVar7 = uVar7 + 0xffff;
                uVar16 = uVar16 - 0x10000;
              }
              lVar10 = *(longlong *)(lVar20 + (longlong)((int)uVar7 >> 0x10) * 8) +
                       (longlong)(int)uVar16 * 0x18;
            }
            else {
              lVar10 = 0;
            }
            if (((*(uint *)(lVar10 + 8) >> 0x1d & 1) != 0) || (*(char *)(lVar9 + 0x7a8) != '\0'))
            goto code_r0x0001418918d8;
            (**(code **)(*plVar19 + 0x280))(plVar19,CONCAT71((int7)((ulonglong)lVar10 >> 8),1));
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
    if (*plVar17 == *plVar14) {
      puVar13 = (undefined8 *)func_0x00014178f2a0(plVar19,&plStack_a0);
      uVar11 = func_0x0001414ddc50(param_1);
      cVar6 = FUN_1414ec750(uVar11,*puVar13,1);
      if (cVar6 != '\0') {
        func_0x000141876010(lVar9,1);
        plVar19 = plStack_88;
        goto code_r0x0001418918a6;
      }
      break;
    }
  }
code_r0x00014189196e:
  func_0x000141876010(lVar9,0);
  plVar19 = plStack_88;
code_r0x0001418918a6:
  if (plVar23 != (longlong *)0x0) {
    FUN_141ca4720(plVar23);
  }
  if (plVar19 != (longlong *)0x0) {
    FUN_141ca4720(plVar19);
  }
code_r0x0001418918ca:
  lVar20 = lRam00000001461958c0;
  iVar21 = iRam00000001461958d4;
code_r0x0001418918d8:
  plVar22 = plVar22 + 1;
  if (plVar22 == plVar1) {
    return;
  }
  goto code_r0x000141891710;
}


