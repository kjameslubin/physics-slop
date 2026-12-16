"""Selection uses only scores on independent validation inputs."""
def key(x,target=.8):
    if x["new_acc"]>=target:
        return (0,x["old_kl"],x["new_loss"],x["step"],x["lr"])
    return (1,-x["new_acc"],x["new_loss"],x["old_kl"],x["step"],x["lr"])


def select(rows):
    return min(rows,key=key)
