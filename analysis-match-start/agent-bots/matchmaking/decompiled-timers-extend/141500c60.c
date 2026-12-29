// Entry: 141500c60
// Requested addresses: 141500d58
// Status: ok

undefined8 FUN_141500c60(longlong param_1,char param_2)

{
  int iVar1;
  undefined8 *puVar2;
  longlong *plVar3;
  longlong lVar4;
  longlong lVar5;
  undefined1 auStack_18 [16];
  
  if (*(char *)(param_1 + 0x2e2) != param_2) {
    func_0x0001414a7420();
    puVar2 = (undefined8 *)FUN_141d7df70(auStack_18,&UNK_144b7e5c8,1);
    iVar1 = FUN_1414a4330(param_1,*puVar2);
    plVar3 = (longlong *)FUN_141d5adb0(auStack_18);
    lVar4 = *plVar3 - *(longlong *)(param_1 + 0x2e8);
    lVar4 = lVar4 + SUB168(SEXT816(-0x29406b2a1a85bd43) * SEXT816(lVar4),8);
    lVar5 = (lVar4 >> 0x17) - (lVar4 >> 0x3f);
    lVar4 = SUB168(SEXT816(-0x7777777777777777) * SEXT816(lVar5),8) + lVar5;
    if (iVar1 <= (int)lVar5 + ((int)(lVar4 >> 5) - (int)(lVar4 >> 0x3f)) * -0x3c) {
      puVar2 = (undefined8 *)FUN_141d5adb0(auStack_18);
      *(undefined8 *)(param_1 + 0x2e8) = *puVar2;
      *(char *)(param_1 + 0x2e2) = param_2;
      FUN_1414f7b40(param_1);
      lVar4 = FUN_1414e04a0(param_1);
      lVar4 = *(longlong *)(lVar4 + 0x140);
      if ((lVar4 == 0) || ((*(char *)(lVar4 + 0x28) == '\0' && (*(char *)(lVar4 + 0x2a) == '\0'))))
      {
        FUN_1415034c0(param_1,param_2);
        return 1;
      }
      FUN_1414fb4e0(param_1,*(undefined1 *)(param_1 + 0x2e2));
      return 1;
    }
  }
  return 0;
}


