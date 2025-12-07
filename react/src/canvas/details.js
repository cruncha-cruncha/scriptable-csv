export const makeDefaultDetails = ({ kind }) => {
  switch (kind) {
    case "A":
      return {};
    case "C":
      return {};
    case "D":
      return {};
    case "E":
      return {};
    case "F":
      return {
        code: {
          title: "Code", // display name
          name: "code", // what this will be in the csv
          kind: "code", // what kind of field
          value: 'def filter(row):\n  return row["Country"] == "Canada"\n',
        },
      };
    case "f":
      return {
        code: {
          title: "Code",
          name: "code",
          kind: "code",
          value: "# any Python code\n",
        },
      };
    case "I":
      return {
        multi_shot: {
          title: "Read all files in directory",
          name: "multi_shot",
          kind: "boolean",
          value: true,
        },
        path: {
          title: "Relative path (a single file or directory, depending on above)",
          name: "path",
          kind: "filepath",
          value: "./",
        },
      };
    case "L":
      return {
        name: {
          title: "File name",
          name: "name",
          kind: "string",
          value: "Cities",
        },
        content: {
          title: "File content",
          name: "content",
          kind: "code",
          value:
            '"City","Country"\n"Ottawa","Canada"\n"Amsterdam","Netherlands"\n"Toronto","Canada"',
        },
      };
    case "M":
      return {
        code: {
          title: "Code",
          name: "code",
          kind: "code",
          value:
            'def merge(header, vals):\n  if header == \'City\':\n    return ",".join(vals)\n  else:\n    return ""\n',
        },
      };
    case "N":
      return {};
    case "O":
      return {
        omit_empty: {
          title: "Omit empty files",
          name: "omit_empty",
          kind: "boolean",
          value: true,
        },
        overwrite: {
          title: "Overwrite file if it already exists",
          name: "overwrite",
          kind: "boolean",
          value: false,
        },
        create: {
          title: "Create parent directory if needed",
          name: "create",
          kind: "boolean",
          value: true,
        },
        path: {
          title: "Output file path (a relative directory)",
          name: "path",
          kind: "filepath",
          value: "./output",
        },
      };
    case "S":
      return {
        code: {
          title: "Code",
          name: "code",
          kind: "code",
          value:
            'def sort(row_1, row_2):\n  if row_1["Country"] < row_2["Country"]:\n    return -1\n  elif row_1["Country"] > row_2["Country"]:\n    return 1\n  else:\n    return 0\n',
        },
      };
    case "X":
      return {
        code: {
          title: "Code",
          name: "code",
          kind: "code",
          value:
            'def product(row_1, row_2):\n  return row_1["Country"] == row_2["Country"]\n',
        },
      };
    case "Y":
      return {
        new_header: {
          title: "New column name",
          name: "new_header",
          kind: "string",
          value: "Summary",
        },
        code: {
          title: "Code",
          name: "code",
          kind: "code",
          value:
            'def synth(row):\n  return row["City"] + " in " + row["Country"]\n',
        },
      };
  }
};
