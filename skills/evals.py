import json
import sys

from pi_agent.coding import PiClient

skill_path = sys.argv[1]
eval_path = sys.argv[2]


with open(skill_path, 'r', encoding='utf-8') as file:
    data = json.load(file)

# load the eval

def run(evals: dict, allow_edits: bool = False) -> str:
    for eval in evals:
      prompt = f"/skill:{evals['skill_name']} {eval['prompt']}" if skill_name else prompt
      with PiClient(coding_tools=allow_edits) as pi:
          result = pi.run(prompt)
          return result.text


